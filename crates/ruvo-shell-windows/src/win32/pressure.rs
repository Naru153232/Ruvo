//! OS のメモリ不足の知らせを別のスレッドで待ち、ウィンドウに伝える。
//!
//! 主な機能
//! - `LowMemoryResourceNotification` の監視と、知らせの間引き
//! - 終了時のスレッドの停止

use std::thread::{self, JoinHandle};

use ruvo_platform::MEMORY_WARNING_INTERVAL;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Memory::{
	CreateMemoryResourceNotification, LowMemoryResourceNotification,
};
use windows::Win32::System::Threading::{
	CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::PCWSTR;

/// メモリが足りないことを、自分に知らせるメッセージ。
pub const WM_MEMORY: u32 = WM_APP + 9;

/// 動いている監視。手放すと、スレッドを止めて終わりを待つ。
pub struct Monitor {
	/// スレッドに終了を知らせる出来事の番号。
	stop: isize,
	thread: Option<JoinHandle<()>>,
}

impl Drop for Monitor {
	/// スレッドを起こして終わらせ、出来事を閉じる。
	fn drop(&mut self) {
		let stop = HANDLE(self.stop as *mut _);

		// SAFETY: stop は watch で作り、ここで閉じるまで有効である。
		if unsafe { SetEvent(stop) }.is_err() {
			// 止められないスレッドは待たない。出来事は、プロセスの終了まで開いておく。
			return;
		}

		if let Some(thread) = self.thread.take() {
			let _ = thread.join();
		}

		// SAFETY: 使っていたスレッドは終わったので、一度だけ閉じる。
		let _ = unsafe { CloseHandle(stop) };
	}
}

/// 監視を始める。OS が用意できなければ None。
pub fn watch(window: HWND) -> Option<Monitor> {
	// SAFETY: 定数を渡して、この呼び出しが所有する番号を受け取る。
	let low = unsafe { CreateMemoryResourceNotification(LowMemoryResourceNotification) }.ok()?;
	// SAFETY: 名前のない、手動で戻す出来事を作る。属性と名前は渡さない。
	let Ok(stop) = (unsafe { CreateEventW(None, true, false, PCWSTR::null()) }) else {
		// SAFETY: 作ったばかりで、ほかに渡していない。
		let _ = unsafe { CloseHandle(low) };

		return None;
	};
	// 番号は、別のスレッドへ数値として渡す。
	let (low, stop, window) = (low.0 as isize, stop.0 as isize, window.0 as isize);
	let thread = thread::spawn(move || wait(low, stop, window));

	Some(Monitor {
		stop,
		thread: Some(thread),
	})
}

/// 不足を待ってウィンドウに知らせる。終了の出来事が来たら戻る。
fn wait(low: isize, stop: isize, window: isize) {
	let low = HANDLE(low as *mut _);
	let stop = HANDLE(stop as *mut _);
	let interval = MEMORY_WARNING_INTERVAL.as_millis() as u32;

	loop {
		// 終了を先に置き、両方が届いているときは終わる。
		// SAFETY: low はこのスレッドだけが持つ。stop は、このスレッドの終了を待ってから閉じられる。
		let woke = unsafe { WaitForMultipleObjects(&[stop, low], false, INFINITE) };

		if woke.0 != WAIT_OBJECT_0.0 + 1 {
			break;
		}

		// SAFETY: 番号だけを送る。閉じた後のウィンドウなら失敗するだけである。
		let _ = unsafe {
			PostMessageW(
				Some(HWND(window as *mut _)),
				WM_MEMORY,
				WPARAM(0),
				LPARAM(0),
			)
		};

		// 不足が続く間は知らせが立ったままなので、次まで間を空ける。
		// SAFETY: 上と同じく、stop はまだ閉じられていない。
		if unsafe { WaitForSingleObject(stop, interval) } == WAIT_OBJECT_0 {
			break;
		}
	}

	// SAFETY: このスレッドだけが持つ番号を、一度だけ閉じる。
	let _ = unsafe { CloseHandle(low) };
}
