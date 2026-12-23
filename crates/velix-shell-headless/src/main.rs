//! ウィンドウを使わずにアプリを動かし、画面をPNGにする。CIと、開発環境の動作確認に使う。
//!
//! 使い方は2つある。
//! - 引数なし: `velix dev` が渡す環境変数で開発サーバーにつなぎ、更新のたびに描く。
//! - `velix-shell-headless 更新.json [--tap x,y]...`: 1回分の更新を読み、順に押してから描いて終わる。
//!   時計は実際の時間と関係なく進むので、毎回同じ結果になる。
//!
//! 環境変数
//! - `VELIX_HEADLESS_OUT`: 画像の保存先。なければ保存しない。
//! - `VELIX_HEADLESS_SIZE`: 画面の大きさ。例: `800x600`(既定)。
//! - `VELIX_HEADLESS_SCALE`: 物理ピクセルの倍率。既定は1。

mod app;
mod host;
mod picture;

use std::process::ExitCode;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use velix_dev_client::{DevConfig, DevLink, LinkEvent};
use velix_platform::{Point, Viewport};
use velix_protocol::ServerMessage;

use app::App;

/// 失敗の説明。そのまま表示する。
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// 処理を選んで実行する。
fn main() -> ExitCode {
	let arguments: Vec<String> = std::env::args().skip(1).collect();
	let result = match arguments.split_first() {
		None => run_live(),
		Some((file, rest)) => run_once(file, rest),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("velix-shell-headless: {error}");
			ExitCode::FAILURE
		}
	}
}

/// 環境変数から画面の大きさを読む。
fn viewport() -> Result<Viewport> {
	let variable = |name, default: &str| std::env::var(name).unwrap_or_else(|_| default.to_owned());
	let size = variable("VELIX_HEADLESS_SIZE", "800x600");
	let (width, height) = size
		.split_once('x')
		.ok_or("VELIX_HEADLESS_SIZE は 800x600 の形で指定してください")?;
	let scale = variable("VELIX_HEADLESS_SCALE", "1");
	Ok(Viewport::new(
		width.parse()?,
		height.parse()?,
		scale.parse()?,
	))
}

/// 開発サーバーにつなぎ、止められるまで更新を反映する。
fn run_live() -> Result<()> {
	let (sender, events) = channel();
	let link = DevLink::start(DevConfig::from_env()?, "headless", move |event| {
		// 受け取る側が終わっていれば、捨ててよい。
		let _ = sender.send(event);
	})?;
	let mut app = App::new(viewport()?, None)?;
	loop {
		match events.recv_timeout(app.time_to_wait()) {
			Ok(LinkEvent::Message(json)) => match ServerMessage::from_json(&json) {
				Ok(ServerMessage::Update(update)) => app.engine.apply_update(update),
				Ok(ServerMessage::Diagnostic { message }) => {
					if let Some(message) = message {
						eprintln!("{message}");
					}
				}
				Err(error) => eprintln!("更新を読めません: {error}"),
			},
			Ok(LinkEvent::Connected) => println!("開発サーバーに接続しました"),
			Ok(LinkEvent::Disconnected(reason)) => {
				eprintln!("開発サーバーとの接続が切れました: {reason}");
			}
			Err(RecvTimeoutError::Timeout) => {}
			Err(RecvTimeoutError::Disconnected) => return Ok(()),
		}
		app.advance(Duration::ZERO)?;
		for message in app.take_messages() {
			link.send(&message);
		}
	}
}

/// 1回分の更新を反映し、順に押した後の画面を描く。アプリの例外があれば失敗する。
fn run_once(file: &str, arguments: &[String]) -> Result<()> {
	let ServerMessage::Update(update) = ServerMessage::from_json(&std::fs::read_to_string(file)?)?
	else {
		return Err("画面の初期化には update が必要です".into());
	};
	let mut app = App::new(viewport()?, Some(0.0))?;
	app.engine.apply_update(update);
	app.finish_motion()?;
	for pair in arguments.chunks(2) {
		let ["--tap", position] = [&*pair[0], pair.get(1).map_or("", |text| text)] else {
			return Err(format!("知らない引数です: {}", pair[0]).into());
		};
		let (x, y) = position
			.split_once(',')
			.ok_or("--tap は x,y で指定してください")?;
		app.tap(Point {
			x: x.parse()?,
			y: y.parse()?,
		});
		app.finish_motion()?;
	}
	let failed = app.take_messages().into_iter().any(|message| {
		println!("{}", message.to_json());
		matches!(message, velix_protocol::EngineMessage::Error(_))
	});
	if failed {
		return Err("アプリでエラーが起きました".into());
	}
	Ok(())
}
