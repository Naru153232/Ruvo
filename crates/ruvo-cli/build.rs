//! `ruvo version` に出す版の文字列を決める。
//!
//! 手元で入れた本体は `0.1.0 (dev.3 1a2b3c4)` のように開発版の番号を付け、
//! 配布用 (`RUVO_DISTRIBUTION`) は版だけにする。

use std::env;

/// 版の文字列を `RUVO_VERSION_TEXT` として本体に渡す。
fn main() {
	println!("cargo:rerun-if-changed=build.rs");
	println!("cargo:rerun-if-env-changed=RUVO_DEV_VERSION");
	println!("cargo:rerun-if-env-changed=RUVO_DISTRIBUTION");

	let mut version = env::var("CARGO_PKG_VERSION").unwrap_or_default();

	if env::var_os("RUVO_DISTRIBUTION").is_none() {
		match env::var("RUVO_DEV_VERSION") {
			Ok(dev) => version.push_str(&format!(" ({dev})")),
			Err(_) => version.push_str(" (dev)"),
		}
	}

	println!("cargo:rustc-env=RUVO_VERSION_TEXT={version}");
}
