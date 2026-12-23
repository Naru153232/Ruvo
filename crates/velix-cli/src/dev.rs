//! `velix dev` の本体。監視・変換・送信は全プラットフォーム共通。

use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::platform::{App, Driver, LaunchOptions};
use crate::server::{Event, Server};
use crate::typecheck::Checker;
use crate::watch::Changes;
use anyhow::{Result, bail};
use velix_compiler::Compiler;
use velix_protocol::{EngineMessage, ServerMessage, Update};

/// 監視と通信を確認する間隔。
const TICK: Duration = Duration::from_millis(25);
/// 保存の直後だけ短く待ち、端末からの応答を速やかに処理する。
const ACTIVE_TICK: Duration = Duration::from_millis(3);

/// 起動する相手。
pub struct Target {
	pub driver: Box<dyn Driver>,
	pub artifact: PathBuf,
}

/// 端末に絶対パスを渡さず、起動し直しても同じプロジェクトを識別する。
fn project_scope(root: &Path) -> Result<String> {
	use sha2::{Digest, Sha256};
	let path = root.canonicalize()?;
	let digest = Sha256::digest(path.as_os_str().as_encoded_bytes());

	Ok(format!("{digest:x}"))
}

/// アプリを起動し、全部終了するか Ctrl+C まで、保存のたびに差分を送る。
pub fn run(
	root: &Path,
	source: &Path,
	entry: &str,
	targets: &[Target],
	options: &LaunchOptions,
	development: crate::config::Development,
) -> Result<()> {
	let stop = Arc::new(AtomicBool::new(false));
	let flag = stop.clone();

	ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst))?;

	// 最初の変換中の保存を取りこぼさないように、監視を先に始める。
	let mut changes = development
		.hot_reload
		.then(|| Changes::watch(root))
		.transpose()?;
	let mut state = State::new(root, source, entry, development.preserve_state);

	state.compile(&[]);

	let mut server = Server::start()?;
	let mut apps = Vec::new();
	let mut options = options.clone();

	options.storage_scope = project_scope(root)?;

	for target in targets {
		let (url, token) = (server.url(), &server.token);

		apps.push(
			target
				.driver
				.launch(&target.artifact, &url, token, &options)?,
		);
	}

	eprintln!("Engine の接続を待っています（終了は Ctrl+C）");

	let mut failure = None;
	let mut updated = Instant::now();

	while !stop.load(Ordering::SeqCst) && !apps.is_empty() {
		let interval = if updated.elapsed() < Duration::from_millis(120) {
			ACTIVE_TICK
		} else {
			TICK
		};
		let paths = match &mut changes {
			Some(watcher) => watcher.poll(interval)?,
			None => {
				std::thread::sleep(interval);
				None
			}
		};

		if let Some(paths) = paths {
			if paths.contains(&root.join(velix_compiler::CONFIG_FILE)) {
				eprintln!("velix.config.ts の設定を読み直すには velix dev を再起動してください");
			}

			send_changes(&mut state, &mut server, &paths);
			updated = Instant::now();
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
	let before = state.diagnostic.take();
	let next = state.compile(paths);

	if before != state.diagnostic {
		server.send(None, &state.diagnostic_json());
	}

	let Some(update) = next else {
		return;
	};

	if !server.has_clients() {
		return;
	}

	eprintln!(
		"#{} 送信: モジュール {}、スタイル {}、アセット {}、削除 {}（変換 {:.0} ms）",
		update.rev,
		update.modules.len(),
		update.styles.len(),
		update.assets.len(),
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

				if state.diagnostic.is_some() {
					server.send(Some(id), &state.diagnostic_json());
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
	root: PathBuf,
	diagnostic: Option<String>,
	/// 直近に送った CSS のうち、Engine が読めない箇所。
	css_warnings: Vec<crate::styles::CssWarning>,
	compiler: Compiler,
	checker: Checker,
	preserve_state: bool,
	rev: u64,
}

impl State {
	/// 検査と変換を同じプロジェクトのルートで開始する。
	fn new(root: &Path, source: &Path, entry: &str, preserve_state: bool) -> Self {
		Self {
			root: root.to_owned(),
			diagnostic: None,
			css_warnings: Vec::new(),
			compiler: Compiler::new(root, entry).with_cache(crate::project::compiler_cache(root)),
			preserve_state,
			checker: Checker::new(root, source),
			rev: 0,
		}
	}

	/// 初回に失敗した場合にも、接続してきた端末に診断を送る。
	fn diagnostic_json(&self) -> String {
		ServerMessage::Diagnostic {
			message: self.diagnostic.clone(),
		}
		.to_json()
	}

	/// 変更を変換して、Engine に送る差分があれば返す。
	/// 失敗した変更は、次に成功したときの差分にコンパイラが含める。
	fn compile(&mut self, paths: &[PathBuf]) -> Option<Update> {
		self.diagnostic = None;

		let update = match self
			.checker
			.validate(paths)
			.and_then(|pending| self.compiler.apply_changes(&pending))
		{
			Ok(set) if set.is_empty() => None,
			Ok(set) => {
				self.rev += 1;
				let mut update = set.into_update(self.rev);

				// CSS を含まない差分では、前回の警告を残す。
				if !update.styles.is_empty() {
					let found = crate::styles::warnings(&self.root, &update.styles);

					// 別の CSS を保存しても、表示済みの警告は繰り返さない。
					for warning in &found {
						if !self.css_warnings.contains(warning) {
							eprintln!("{warning}");
						}
					}

					self.css_warnings = found;
				}

				update.reset_state =
					!self.preserve_state && self.rev > 1 && !update.modules.is_empty();
				Some(update)
			}
			Err(error) => {
				self.diagnostic = Some(crate::diagnostic::describe(&self.root, &error));
				let code = error
					.0
					.first()
					.map(crate::diagnostic::code)
					.unwrap_or_default();

				eprintln!("変換エラー {code}:\n{error}");
				None
			}
		};

		self.report_entry();
		update
	}

	/// 変換が成功しても、入口が画面を返さなければ空の画面になるため、端末に知らせる。
	/// 画面を持たないモジュールを入口にした開発も続けられるよう、更新は止めない。
	fn report_entry(&self) {
		if self.diagnostic.is_some() {
			return;
		}

		if let Some(problem) = self.compiler.entry_problem() {
			eprintln!("注意: {}", velix_compiler::Diagnostics(vec![problem]));
		}
	}
}

/// Engine からの返事を表示する。
fn report(platform: &str, message: EngineMessage) {
	match message {
		EngineMessage::Applied { rev, ms } => {
			eprintln!("#{rev} エンジンに反映しました: {platform}（{ms:.2} ms）")
		}
		EngineMessage::Presented { rev } => {
			eprintln!("#{rev} 描画確認: {platform}")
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

#[cfg(test)]
mod tests {
	use super::*;
	use std::fs;

	/// 同じプロジェクトの別表記でも領域を統一し、別プロジェクトとは区別する。
	#[test]
	fn storage_scope_follows_project_root() {
		let dir = tempfile::tempdir().unwrap();
		let root = dir.path();
		let child = root.join("別の本棚");

		fs::create_dir(&child).unwrap();
		let scope = project_scope(root).unwrap();

		assert_eq!(scope.len(), 64);
		assert_eq!(project_scope(&child.join("..")).unwrap(), scope);
		assert_ne!(project_scope(&child).unwrap(), scope);
	}

	/// 型エラーがあった保存と修正が別ファイルでも、修正後に両方を反映する。
	#[test]
	#[ignore = "Node.js と packages/velix の開発依存が必要"]
	fn typed_updates_recover_across_files() {
		let dir = tempfile::tempdir().unwrap();
		let root = dir.path();
		let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
		let config =
			r#"{"compilerOptions":{"target":"es2022","strict":true,"types":[],"lib":["es2022"]}}"#;

		fs::write(root.join("tsconfig.json"), config).unwrap();
		let app = root.join("app.ts");
		let dep = root.join("data.ts");
		let style = root.join("theme.css");

		fs::write(
			&app,
			"import './theme.css'; import { x } from './data'; export const y: number = x;",
		)
		.unwrap();
		fs::write(&dep, "export const x = 42;").unwrap();
		fs::write(&style, "text { color: red; }").unwrap();
		let mut state = State::new(root, &source, "app.ts", true);
		let initial = state.compile(&[]).unwrap();
		let last = state.compiler.snapshot();

		fs::write(&dep, "export const x = '文字';").unwrap();
		assert!(state.compile(&[dep]).is_none());
		assert!(state.diagnostic.as_deref().unwrap().contains("TS2322"));
		assert_eq!(state.compiler.snapshot(), last);
		assert_eq!(state.rev, initial.rev);
		fs::write(&style, "text { color: blue; }").unwrap();
		assert!(state.compile(std::slice::from_ref(&style)).is_none());
		fs::write(
			&app,
			"import './theme.css'; import { x } from './data'; export const y: string = x.trim();",
		)
		.unwrap();
		let update = state.compile(&[app]).unwrap();

		assert!(state.diagnostic.is_none());
		assert_eq!(update.rev, initial.rev + 1);
		assert_eq!(update.modules.len(), 2);
		assert_eq!(update.styles.len(), 1);
		assert!(update.styles[0].css.contains("blue"));
		assert!(state.compile(&[]).is_none());
		assert!(state.css_warnings.is_empty());

		// 保存した CSS を Engine が読めないときは、CLI にもファイルと行を知らせる。
		fs::write(&style, "text {\n\tfloat: left;\n}").unwrap();
		state.compile(&[style]).unwrap();

		assert_eq!(state.css_warnings.len(), 1);
		assert_eq!(state.css_warnings[0].file, "theme.css");
		assert_eq!(state.css_warnings[0].line, 2);
	}
}
