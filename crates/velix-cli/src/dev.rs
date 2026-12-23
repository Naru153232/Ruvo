//! `velix dev` の本体。監視・変換・送信は全プラットフォーム共通。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use velix_protocol::{EngineMessage, ServerMessage, Update};

use crate::compile::{Compile, Snapshot};
use crate::platform::Driver;
use crate::server::{Event, Server};
use crate::watch::Changes;

const TICK: Duration = Duration::from_millis(15);

pub fn run(
    root: &Path,
    driver: &dyn Driver,
    artifact: &Path,
    compiler: &mut dyn Compile,
) -> Result<()> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst))?;

    // 最初の変換中の保存を取りこぼさないように、監視を先に始める。
    let mut changes = Changes::watch(root)?;
    let mut state = State {
        compiler,
        snapshot: None,
        failed: BTreeSet::new(),
        rev: 0,
    };
    state.compile(&[]);

    let mut server = Server::start()?;
    let mut app = driver.launch(artifact, &server.url(), &server.token)?;
    eprintln!("Engine の接続を待っています（終了は Ctrl+C）");

    while !stop.load(Ordering::SeqCst) {
        if let Some(paths) = changes.poll(TICK)? {
            let started = Instant::now();
            if let Some(update) = state.compile(&paths)
                && server.has_clients()
            {
                eprintln!(
                    "#{} 送信: モジュール {}、スタイル {}、削除 {}（変換 {:.0} ms）",
                    update.rev,
                    update.modules.len(),
                    update.styles.len(),
                    update.removed.len(),
                    started.elapsed().as_secs_f64() * 1000.0
                );
                server.send(None, &ServerMessage::Update(update).to_json());
            }
        }
        for event in server.poll() {
            match event {
                Event::Joined(id, platform) => {
                    eprintln!("接続しました: {platform}");
                    if let Some(snapshot) = &state.snapshot {
                        let full = ServerMessage::Update(snapshot.full(state.rev));
                        server.send(Some(id), &full.to_json());
                    }
                }
                Event::Left(platform) => eprintln!("切断されました: {platform}"),
                Event::Message(platform, message) => report(&platform, message),
            }
        }
        if let Some(status) = app.exited()? {
            // Ctrl+C はアプリにも届くので、先に終わっていても正常終了にする。
            std::thread::sleep(TICK);
            if stop.load(Ordering::SeqCst) || status.success() {
                eprintln!("アプリが終了しました");
                return Ok(());
            }
            bail!("アプリが異常終了しました（{status}）");
        }
    }
    Ok(())
}

struct State<'a> {
    compiler: &'a mut dyn Compile,
    /// 一度も変換に成功していなければ None。
    snapshot: Option<Snapshot>,
    /// 失敗して、まだ反映されていない変更。
    failed: BTreeSet<PathBuf>,
    rev: u64,
}

impl State<'_> {
    /// 変換して全体像に反映する。Engine に送る差分があれば返す。
    fn compile(&mut self, paths: &[PathBuf]) -> Option<Update> {
        self.failed.extend(paths.iter().cloned());
        let result = match self.snapshot {
            None => self.compiler.build_all(),
            Some(_) => {
                let paths: Vec<_> = self.failed.iter().cloned().collect();
                self.compiler.apply_changes(&paths)
            }
        };
        let mut update = match result {
            Ok(update) => update,
            Err(error) => {
                eprintln!("変換エラー: {error:#}");
                return None;
            }
        };
        self.failed.clear();
        let first = self.snapshot.is_none();
        if !first
            && update.modules.is_empty()
            && update.styles.is_empty()
            && update.removed.is_empty()
        {
            return None;
        }
        self.rev += 1;
        update.rev = self.rev;
        self.snapshot.get_or_insert_default().apply(&update);
        Some(update)
    }
}

fn report(platform: &str, message: EngineMessage) {
    match message {
        EngineMessage::Applied { rev, ms } => {
            eprintln!("#{rev} 画面を更新しました: {platform}（{ms:.0} ms）")
        }
        EngineMessage::Error(error) => {
            let mut place = error.module.unwrap_or_default();
            if let Some(line) = error.line {
                place += &format!(":{line}");
                if let Some(column) = error.column {
                    place += &format!(":{column}");
                }
            }
            eprintln!("エラー ({platform}) {place} {}", error.message);
        }
        EngineMessage::Hello { .. } => {}
    }
}
