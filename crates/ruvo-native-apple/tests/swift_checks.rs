//! 必要な機能だけを選んだ Swift の受け口を、アプリを起動せず iOS の最小対象版で検査する。

#![cfg(target_os = "macos")]

use std::io::Write;
use std::process::{Command, Stdio};

/// CLI と同じ形式でモジュールを一つだけ登録し、追加のファイルに依存していないことを確かめる。
fn check_module(module: &str, files: &[&str]) {
	let mut compiler = Command::new("xcrun")
		.args([
			"--sdk",
			"iphoneos",
			"swiftc",
			"-typecheck",
			"-parse-as-library",
			"-warnings-as-errors",
			"-target",
			"arm64-apple-ios15.0",
			"-module-name",
			"RuvoNative",
			"swift/Bridge.swift",
		])
		.args(files)
		.arg("-")
		.stdin(Stdio::piped())
		.spawn()
		.unwrap();

	writeln!(
		compiler.stdin.take().unwrap(),
		"func ruvoModules() -> [NativeModule] {{ [{module}()] }}\n\
		 func ruvoViews() -> [String: () -> ViewBox] {{ [:] }}"
	)
	.unwrap();

	assert!(compiler.wait().unwrap().success(), "{module}");
}

/// 連絡先、課金、ライブアクティビティを別々に型検査する。端末、画面、通信は使わない。
#[test]
fn typechecks_optional_services() {
	let sdk = Command::new("xcrun")
		.args(["--sdk", "iphoneos", "--show-sdk-path"])
		.output();

	if !sdk.is_ok_and(|output| output.status.success()) {
		eprintln!("iOS SDK がないので、iOS の Swift の検査を飛ばします");
		return;
	}

	check_module("ContactsModule", &["swift/Contacts.swift"]);
	check_module("PurchasesModule", &["swift/Purchases.swift"]);
	check_module(
		"LiveActivitiesModule",
		&[
			"swift/LiveActivityAttributes.swift",
			"swift/Actions.swift",
			"swift/LiveActivities.swift",
		],
	);
	check_module(
		"WidgetActionsModule",
		&[
			"swift/LiveActivityAttributes.swift",
			"swift/Actions.swift",
			"swift/WidgetActions.swift",
		],
	);
}
