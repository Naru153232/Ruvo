//! 開発サーバーへの接続設定の読み取りと検証を担当する。
//!
//! 主な機能
//! - `velix dev android` がアプリ専用領域に書いた設定の解釈
//! - 接続先をこの端末自身（ループバック）に限定する検証
//!
//! `adb reverse` が端末のポートを開発マシンへ中継するので、外部のアドレスは必要ない。

use std::fmt;

use serde::Deserialize;

/// 開発サーバーへの接続設定。
///
/// トークンを誤ってログへ出さないよう、Debug は実装しない。
#[derive(Clone)]
pub struct DevConfig {
	/// `host:port` の形の接続先。
	pub authority: String,
	/// `hello` に載せるトークン。
	pub token: String,
}

/// 接続設定が使えない理由。ファイルの中身は含めない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
	/// JSON として読めないか、値が足りない。
	Invalid,
	/// `ws://host:port` の形ではない。
	InvalidUrl,
	/// ループバック以外を指している。
	NotLocal,
}

impl fmt::Display for ConfigError {
	/// 開発者が次に取る行動の分かる文を書く。
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::Invalid => {
				"開発サーバーの接続設定を読めません。velix dev android から起動し直してください"
			}
			Self::InvalidUrl => "接続先は ws://127.0.0.1:ポート の形で指定してください",
			Self::NotLocal => "接続先に指定できるのは、この端末自身のアドレスだけです",
		})
	}
}

impl std::error::Error for ConfigError {}

/// 設定ファイルの形。
#[derive(Deserialize)]
struct File {
	url: String,
	token: String,
}

impl DevConfig {
	/// `{"url": "ws://127.0.0.1:ポート", "token": "..."}` を読む。
	pub fn parse(json: &str) -> Result<Self, ConfigError> {
		// serde_json の理由には値が含まれることがあるので、捨てる。
		let file: File = serde_json::from_str(json).map_err(|_| ConfigError::Invalid)?;
		if file.token.is_empty() {
			return Err(ConfigError::Invalid);
		}
		Ok(Self {
			authority: local_authority(&file.url)?.to_owned(),
			token: file.token,
		})
	}
}

/// URL から `host:port` を取り出す。ループバック以外は拒否する。
fn local_authority(url: &str) -> Result<&str, ConfigError> {
	let rest = url.strip_prefix("ws://").ok_or(ConfigError::InvalidUrl)?;
	let authority = rest.strip_suffix('/').unwrap_or(rest);
	let (host, port) = authority.rsplit_once(':').ok_or(ConfigError::InvalidUrl)?;
	if !port.parse::<u16>().is_ok_and(|port| port != 0) {
		return Err(ConfigError::InvalidUrl);
	}
	match host {
		"127.0.0.1" | "localhost" | "[::1]" => Ok(authority),
		_ => Err(ConfigError::NotLocal),
	}
}
