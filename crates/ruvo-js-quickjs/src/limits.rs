//! QuickJS が確保できる量と、同期処理がホストを待たせる時間を制限する。

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rquickjs::Runtime;

const MIB: usize = 1024 * 1024;

/// ホストが起動時に選ぶ上限。配布用の事前評価にも同じ値を使う。
#[derive(Clone, Copy, Debug)]
pub struct Limits {
	/// QuickJS が管理する確保量。描画器やホスト側の領域は含まない。
	pub memory_bytes: usize,
	/// 評価または呼び出しと、そこから続く Promise 全体に割り当てる時間。
	pub timeout: Duration,
}

impl Limits {
	/// 開発中の画面と headless では、編集後の復旧を早める。
	pub fn development() -> Self {
		Self {
			memory_bytes: 512 * MIB,
			timeout: Duration::from_secs(5),
		}
	}

	/// 配布用の起動では大きいスクリプトをまとめて評価するため、長めに待つ。
	pub fn packaged() -> Self {
		Self {
			timeout: Duration::from_secs(30),
			..Self::development()
		}
	}

	/// 物理メモリの 4 分の 1 を目安にする。取得できないときは既定値を保つ。
	pub fn with_physical_memory(mut self, bytes: Option<u64>) -> Self {
		if let Some(bytes) = bytes.filter(|&bytes| bytes > 0) {
			self.memory_bytes = (bytes / 4).clamp(128 * MIB as u64, 1024 * MIB as u64) as usize;
		}

		self
	}

	/// 0 は QuickJS では無制限になる。初期化の余地も確保し、最初の GC は早めに行う。
	pub(super) fn install(self, runtime: &Runtime) -> Timer {
		let bytes = self.memory_bytes.clamp(MIB, 1024 * MIB);

		runtime.set_memory_limit(bytes);
		// 次回以降のしきい値は QuickJS が回収直後の確保量に合わせて更新する。
		runtime.set_gc_threshold((bytes / 8).min(8 * MIB));
		Timer::install(runtime, self.timeout)
	}
}

/// 割り込みから読めるのは今回の開始時刻だけ。JS が動く間はロックを保持しない。
pub(super) struct Timer {
	started: Arc<Mutex<Instant>>,
}

impl Timer {
	/// 実行環境ごとに一度だけ登録する。別のスレッドで準備した場合も時計を共有できる。
	fn install(runtime: &Runtime, timeout: Duration) -> Self {
		let started = Arc::new(Mutex::new(Instant::now()));
		let clock = started.clone();

		runtime.set_interrupt_handler(Some(Box::new(move || {
			clock.lock().unwrap_or_else(PoisonError::into_inner).elapsed() >= timeout
		})));
		Self { started }
	}

	/// ホスト側での待機や、準備したスレッドからの受け渡しにかかった時間は数えない。
	pub(super) fn begin(&self) -> Instant {
		let now = Instant::now();

		*self.started.lock().unwrap_or_else(PoisonError::into_inner) = now;
		now
	}
}
