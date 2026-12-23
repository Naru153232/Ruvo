//! `velix dev` の本体。監視・変換・送信は全プラットフォーム共通。

use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::platform::{App, Driver, LaunchOptions};
use crate::server::{Event, Server};
use crate::watch::Changes;
use anyhow::{Result, bail};
use velix_compiler::Compiler;
use velix_protocol::{EngineMessage, ServerMessage, Update};

/// 監視と通信を確認する間隔。
const TICK: Duration = Duration::from_millis(15);

/// 起動する相手。
pub struct Target {
	pub driver: Box<dyn Driver>,
	pub artifact: PathBuf,
}

/// アプリを起動し、全部終了するか Ctrl+C まで、保存のたびに差分を送る。
pub fn run(root: &Path, entry: &str, targets: &[Target], options: &LaunchOptions) -> Result<()> {
	let stop = Arc::new(AtomicBool::new(false));
	let flag = stop.clone();
	ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst))?;

	// 最初の変換中の保存を取りこぼさないように、監視を先に始める。
	let mut changes = Changes::watch(root)?;
	let mut state = State {
		compiler: Compiler::new(root, entry),
		rev: 1,
	};
	if let Err(error) = state.compiler.build_all() {
		eprintln!("変換エラー:\n{error}");
	}

	let mut server = Server::start()?;
	let mut apps = Vec::new();
	for target in targets {
		let (url, token) = (server.url(), &server.token);
		apps.push(
			target
				.driver
				.launch(&target.artifact, &url, token, options)?,
		);
	}
	eprintln!("Engine の接続を待っています（終了は Ctrl+C）");

	let mut failure = None;
	while !stop.load(Ordering::SeqCst) && !apps.is_empty() {
		if let Some(paths) = changes.poll(TICK)? {
			send_changes(&mut state, &mut server, &paths);
		}
		handle_events(&state, &mut server);
		reap(&mut apps, &mut failure, &stop)?;
	}
	match failure {
		Some(status) => bail!("アプリが異常終了しました（{status}）"),
		None => Ok(()),
	}
}

/// 変更を変換し、接続中の全 Engine に送る。
fn send_changes(state: &mut State, server: &mut Server, paths: &[PathBuf]) {
	let started = Instant::now();
	let Some(update) = state.compile(paths) else {
		return;
	};
	if !server.has_clients() {
		return;
	}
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

/// 新しい接続には全件を送り、返事は表示する。
fn handle_events(state: &State, server: &mut Server) {
	for event in server.poll() {
		match event {
			Event::Joined(id, platform) => {
				eprintln!("接続しました: {platform}");
				if let Some(snapshot) = state.compiler.snapshot() {
					let full = ServerMessage::Update(snapshot.into_update(state.rev));
					server.send(Some(id), &full.to_json());
				}
			}
			Event::Left(platform) => eprintln!("切断されました: {platform}"),
			Event::Message(platform, message) => report(&platform, message),
		}
	}
}

/// 終了したアプリを外す。異常終了は覚えておく。
fn reap(
	apps: &mut Vec<Box<dyn App>>,
	failure: &mut Option<ExitStatus>,
	stop: &AtomicBool,
) -> Result<()> {
	let mut index = 0;
	while index < apps.len() {
		let Some(status) = apps[index].exited()? else {
			index += 1;
			continue;
		};
		// Ctrl+C はアプリにも届くので、先に終わっていても正常終了にする。
		std::thread::sleep(TICK);
		if !status.success() && !stop.load(Ordering::SeqCst) {
			*failure = Some(status);
		}
		eprintln!("アプリが終了しました");
		apps.remove(index);
	}
	Ok(())
}

/// コンパイラと、Engine に送った更新の番号。
struct State {
	compiler: Compiler,
	rev: u64,
}

impl State {
	/// 変更を変換して、Engine に送る差分があれば返す。
	/// 失敗した変更は、次に成功したときの差分にコンパイラが含める。
	fn compile(&mut self, paths: &[PathBuf]) -> Option<Update> {
		match self.compiler.apply_changes(paths) {
			Ok(set) if set.is_empty() => None,
			Ok(set) => {
				self.rev += 1;
				Some(set.into_update(self.rev))
			}
			Err(error) => {
				eprintln!("変換エラー:\n{error}");
				None
			}
		}
	}
}

/// Engine からの返事を表示する。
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
