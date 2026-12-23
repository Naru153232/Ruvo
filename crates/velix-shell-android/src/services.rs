//! ホストの共通部分が、OS に頼む処理の境界を定義する。
//!
//! 主な機能
//! - 記録とクリップボード
//! - 描画面への表示
//!
//! Android では bridge.rs と window.rs が、テストでは記録するだけの代役が実装する。

use velix_platform::{LogLevel, RenderError};
use velix_render_cpu::Frame;

/// OS に頼む処理。Engine の処理中に呼ばれるので、ここから Engine を呼び返さない。
pub trait Services {
	/// 開発者向けの記録を出す。
	fn log(&self, level: LogLevel, message: &str);

	/// クリップボードの文字列を読む。
	fn read_clipboard(&self) -> Option<String>;

	/// クリップボードへ文字列を書く。
	fn write_clipboard(&self, text: &str);
}

/// OS が用意した描画面。破棄すると OS に返す。
pub trait Surface {
	/// 乗算済みの RGBA8 の画素を表示する。失敗した描画面はもう使えない。
	fn present(&mut self, frame: Frame<'_>) -> Result<(), RenderError>;
}
