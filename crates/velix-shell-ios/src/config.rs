//! 開発サーバーへの接続情報の読み取りと検証を担当する。
//!
//! 主な機能
//! - 起動時の環境変数から接続先とトークンを読む
//! - 接続先をこの端末自身（ループバック）に限定する

use std::fmt;

use velix_protocol::{DEV_URL_ENV, TOKEN_ENV};

/// 開発サーバーへの接続情報。
///
/// トークンを誤ってログへ出さないよう、Debug は実装しない。
#[derive(Clone, PartialEq, Eq)]
pub struct DevConfig {
	/// `host:port` の形の接続先。
	pub authority: String,
	/// `hello` に載せるトークン。
	pub token: String,
}

/// 接続情報が使えない理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
	/// 接続先かトークンが渡されていない。
	Missing,
	/// `ws://host:port` の形ではない。
	InvalidUrl,
	/// ループバック以外を指している。
	NotLocal,
}

impl fmt::Display for ConfigError {
	/// 開発者が次に取る行動の分かる文を書く。
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::Missing => "開発サーバーの接続先がありません。velix dev ios から起動してください",
			Self::InvalidUrl => "VELIX_DEV_URL は ws://127.0.0.1:ポート の形で指定してください",
			Self::NotLocal => "VELIX_DEV_URL に指定できるのは、この端末自身のアドレスだけです",
		})
	}
}

impl std::error::Error for ConfigError {}

impl DevConfig {
	/// 環境変数を読む関数から接続情報を作る。
	///
	/// シミュレーターでは `SIMCTL_CHILD_` を付けて渡した変数が、接頭辞なしで届く。
	pub fn read(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
		let value = |name| {
			get(name)
				.filter(|v| !v.is_empty())
				.ok_or(ConfigError::Missing)
		};
		let (url, token) = (value(DEV_URL_ENV)?, value(TOKEN_ENV)?);
		Ok(Self {
			authority: local_authority(&url)?.to_owned(),
			token,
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

#[cfg(test)]
mod tests {
	use super::*;

	/// 指定した接続先で読み取った結果を返す。
	fn read(url: &str) -> Result<String, ConfigError> {
		DevConfig::read(|name| Some(if name == DEV_URL_ENV { url } else { "t" }.to_owned()))
			.map(|config| config.authority)
	}

	/// CLI が渡す形を受け付ける。
	#[test]
	fn accepts_loopback() {
		assert_eq!(read("ws://127.0.0.1:4000").as_deref(), Ok("127.0.0.1:4000"));
		assert_eq!(read("ws://[::1]:4000/").as_deref(), Ok("[::1]:4000"));
	}

	/// 外部の接続先や、ループバックに見せかけた名前を拒否する。
	#[test]
	fn rejects_other_targets() {
		assert_eq!(read("ws://example.com:80"), Err(ConfigError::NotLocal));
		assert_eq!(
			read("ws://127.0.0.1.example.com:80"),
			Err(ConfigError::NotLocal)
		);
		assert_eq!(
			read("ws://127.0.0.1:80@example.com:80"),
			Err(ConfigError::NotLocal)
		);
		assert_eq!(read("http://127.0.0.1:80"), Err(ConfigError::InvalidUrl));
		assert_eq!(read("ws://127.0.0.1"), Err(ConfigError::InvalidUrl));
		assert_eq!(read("ws://127.0.0.1:80/path"), Err(ConfigError::InvalidUrl));
	}

	/// 変数がない場合は、直接起動されたと判断できる。
	#[test]
	fn reports_missing() {
		assert!(DevConfig::read(|_| None).is_err_and(|e| e == ConfigError::Missing));
	}
}
