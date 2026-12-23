//! 開発サーバーの接続設定の読み取りを確認する。

#![cfg(feature = "development")]

use velix_shell_android::config;

/// CLI が書く形を受け付ける。
#[test]
fn reads_the_file() {
	let config = config::parse(r#"{"url":"ws://127.0.0.1:4000","token":"secret"}"#);
	let config = config.ok().unwrap();

	assert_eq!(
		(&*config.authority, &*config.token),
		("127.0.0.1:4000", "secret")
	);
}

/// 外部の接続先、空のトークン、壊れた内容を拒否し、理由に中身を含めない。
#[test]
fn rejects_bad_files_without_leaking() {
	for json in [
		r#"{"url":"ws://10.0.2.2:80","token":"secret"}"#,
		r#"{"url":"ws://127.0.0.1:80","token":""}"#,
		r#"{"url":5,"token":"secret"}"#,
		r#"{"url":"ws://127.0.0.1:80","token":"secret"#,
		"",
	] {
		let error = config::parse(json).err().expect(json);

		assert!(
			!error.contains("secret") && !error.contains("10.0.2.2"),
			"{error}"
		);
	}
}
