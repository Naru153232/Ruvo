//! 開発サーバーの接続設定の読み取りを確認する。

use velix_shell_android::config::{ConfigError, DevConfig};

/// 指定した接続先で読み取った結果を返す。
fn read(url: &str) -> Result<String, ConfigError> {
	let json = serde_json::json!({ "url": url, "token": "secret" }).to_string();
	DevConfig::parse(&json).map(|config| config.authority)
}

/// CLI が書く形を受け付ける。
#[test]
fn accepts_loopback() {
	assert_eq!(read("ws://127.0.0.1:4000").as_deref(), Ok("127.0.0.1:4000"));
	assert_eq!(
		read("ws://localhost:4000/").as_deref(),
		Ok("localhost:4000")
	);
	assert_eq!(read("ws://[::1]:4000").as_deref(), Ok("[::1]:4000"));
}

/// 外部の接続先や、ループバックに見せかけた名前を拒否する。
#[test]
fn rejects_other_targets() {
	for url in [
		"ws://10.0.2.2:80",
		"ws://127.0.0.1.example.com:80",
		"ws://127.0.0.1:80@example.com:80",
	] {
		assert_eq!(read(url), Err(ConfigError::NotLocal), "{url}");
	}
	for url in [
		"wss://127.0.0.1:80",
		"ws://127.0.0.1",
		"ws://127.0.0.1:0",
		"ws://127.0.0.1:80/path",
	] {
		assert_eq!(read(url), Err(ConfigError::InvalidUrl), "{url}");
	}
}

/// 空のトークンと壊れた内容を拒否し、理由に中身を含めない。
#[test]
fn rejects_broken_files_without_leaking() {
	let empty = r#"{"url":"ws://127.0.0.1:1","token":""}"#;
	assert_eq!(DevConfig::parse(empty).err(), Some(ConfigError::Invalid));
	let error = DevConfig::parse(r#"{"token":"secret","url":5}"#)
		.err()
		.unwrap();
	assert_eq!(error, ConfigError::Invalid);
	assert!(!error.to_string().contains("secret"));
}
