//! 開発版で、メニューの選択から画面の移動までにかかった時間を記録する。

use std::cell::Cell;
use std::time::{Duration, Instant};

thread_local! {
	/// 最後にメニューの項目を選んだ時刻。
	static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// 計り始める。
pub(super) fn start(step: &str) {
	STARTED.set(Some(Instant::now()));
	mark(step);
}

/// 計り始めてから 10 秒以内なら、経過時間を出す。
pub(super) fn mark(step: &str) {
	if let Some(started) = STARTED.get()
		&& started.elapsed() < Duration::from_secs(10)
	{
		eprintln!("[timing] {step}: {} ms", started.elapsed().as_millis());
	}
}
