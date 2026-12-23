//! Android 仮想端末の起動とアプリ接続。

mod emulator;
mod session;

#[cfg(test)]
mod tests {
	use super::*;

	/// 開発マシンの仮想端末を起動する。明示して実行する結合検査だけで使う。
	#[test]
	#[ignore = "Android SDK と作成済みの AVD が必要"]
	fn connect_to_avd() {
		let device = emulator::Device::connect(None).unwrap();
		assert!(matches!(
			device.target,
			"aarch64-linux-android" | "x86_64-linux-android"
		));
	}
}
