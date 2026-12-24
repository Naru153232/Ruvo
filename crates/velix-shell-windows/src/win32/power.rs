//! バックグラウンド処理の条件にする、通信と電源の状態を調べる。

use velix_desktop::Conditions;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

/// 電源につながっていないことを示す ACLineStatus の値。
const OFFLINE: u8 = 0;

// SAFETY: wininet.h の宣言と同じ形。windows クレートの機能を増やさず、この一つだけを使う。
#[link(name = "wininet")]
unsafe extern "system" {
	fn InternetGetConnectedState(flags: *mut u32, reserved: u32) -> i32;
}

/// 予約のスレッドが使う調べ方を返す。
pub fn conditions() -> Conditions {
	Conditions { online, on_power }
}

/// ネットワークへの接続があるか。通信はしない。
fn online() -> bool {
	let mut flags = 0;

	// SAFETY: 書き込み先は呼び出しの間有効で、予約の値には 0 を渡す決まりである。
	unsafe { InternetGetConnectedState(&mut flags, 0) != 0 }
}

/// 状態を読めないときと、電池のない PC では、つながっているとみなす。
fn on_power() -> bool {
	let mut status = SYSTEM_POWER_STATUS::default();

	// SAFETY: 書き込み先は、呼び出しの間有効な SYSTEM_POWER_STATUS である。
	let read = unsafe { GetSystemPowerStatus(&mut status) };

	read.is_err() || status.ACLineStatus != OFFLINE
}
