//! 開発サーバーの接続設定のファイルを読む。
//!
//! 主な機能
//! - `velix dev android` がアプリ専用領域に書いた JSON の解釈
//!
//! 接続先は velix-dev-client がこの端末自身に限定する。`adb reverse` が端末のポートを
//! 開発マシンへ中継するので、外部のアドレスは必要ない。

use serde::Deserialize;
use velix_dev_client::DevConfig;

/// 設定ファイルの形。
#[derive(Deserialize)]
struct File {
	url: String,
	token: String,
}

/// `{"url": "ws://127.0.0.1:ポート", "token": "..."}` を読む。失敗したら、表示する説明を返す。
pub fn parse(json: &str) -> Result<DevConfig, String> {
	// serde_json の理由には値が含まれることがあるので、捨てる。
	let file: File = serde_json::from_str(json).map_err(|_| {
		"開発サーバーの接続設定を読めません。\nvelix dev android から起動し直してください"
			.to_owned()
	})?;
	DevConfig::new(&file.url, &file.token).map_err(|error| error.to_string())
}
