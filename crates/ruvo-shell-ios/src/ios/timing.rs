//! 開発版で、メニューの選択から画面の移動までの順序と時刻を記録する。
//!
//! 時刻は Engine の時計と同じ起点から数えるので、SDK が `performance.now()` で出す行と並べられる。
//! 操作の番号はメニューの依頼の番号で、後から届く完了の処理は自分の番号を付けて記録する。
//! 配布版では何もしない。

#[cfg(feature = "development")]
use std::cell::Cell;
#[cfg(feature = "development")]
use std::time::Instant;

/// 記録を続ける時間(ミリ秒)。
#[cfg(feature = "development")]
const WINDOW: f64 = 5_000.0;

#[cfg(feature = "development")]
thread_local! {
	/// Engine の時計の起点。
	static ORIGIN: Cell<Option<Instant>> = const { Cell::new(None) };
	/// 今の操作の番号と、始めた時刻(ミリ秒)。
	static CURRENT: Cell<Option<(u32, f64)>> = const { Cell::new(None) };
}

/// 起点からの時間(ミリ秒)。
#[cfg(feature = "development")]
fn now() -> f64 {
	let origin = ORIGIN.get().unwrap_or_else(|| {
		let now = Instant::now();

		ORIGIN.set(Some(now));
		now
	});

	origin.elapsed().as_secs_f64() * 1000.0
}

/// 1行を出す。
#[cfg(feature = "development")]
fn print(operation: u32, at: f64, step: &str) {
	let since = CURRENT
		.get()
		.filter(|(current, _)| *current == operation)
		.map_or(String::new(), |(_, started)| {
			format!(" +{:.1}", at - started)
		});

	eprintln!("[timing] op={operation} at={at:.1}{since} {step}");
}

/// Engine の時計の起点を覚える。
pub(super) fn origin(_started: std::time::Instant) {
	#[cfg(feature = "development")]
	ORIGIN.set(Some(_started));
}

/// 操作の記録を始める。前の操作の後から届く処理は、番号で見分ける。
pub(super) fn begin(_operation: u32, _step: &str) {
	#[cfg(feature = "development")]
	{
		CURRENT.set(Some((_operation, now())));
		mark_for(_operation, _step);
	}
}

/// 指定した操作の段階を記録する。
pub(super) fn mark_for(_operation: u32, _step: &str) {
	#[cfg(feature = "development")]
	print(_operation, now(), _step);
}

/// 今の操作の段階を記録する。操作がないときは何もしない。
pub(super) fn mark(_step: &str) {
	#[cfg(feature = "development")]
	if let Some((operation, started)) = CURRENT.get() {
		let at = now();

		if at - started < WINDOW {
			print(operation, at, _step);
		}
	}
}
