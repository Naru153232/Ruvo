//! 次に描く時刻と、Engine を起こす時刻を管理する。
//!
//! 主な機能
//! - 画面の更新の間隔に合わせた描画の間引き
//! - 指定時刻の呼び出しの予約

use std::time::{Duration, Instant};

/// 更新の間隔が分からない画面で使う、1秒あたりの回数（1000分の1単位）。
const DEFAULT_RATE: u32 = 60_000;

/// 予約した処理の時刻。
pub struct Clock {
	/// 描く必要があるか。
	frame: bool,
	/// 最後に描き始めた時刻。
	drawn: Option<Instant>,
	/// 描く間隔。画面側が描く時期を知らせる場合は0にする。
	interval: Duration,
	wake: Option<Instant>,
}

impl Clock {
	/// 何も予約していない状態で始める。`paced` は、画面側が描く時期を知らせるかを表す。
	pub fn new(paced: bool, rate: Option<u32>) -> Self {
		let rate = rate.filter(|rate| *rate > 0).unwrap_or(DEFAULT_RATE);
		let interval = if paced {
			Duration::ZERO
		} else {
			Duration::from_secs_f64(1000.0 / f64::from(rate))
		};

		Self {
			frame: false,
			drawn: None,
			interval,
			wake: None,
		}
	}

	/// 次の更新で描くよう予約する。
	pub fn request_frame(&mut self) {
		self.frame = true;
	}

	/// 間隔を待たずに描くよう予約する。ウィンドウの大きさを変えている間に使う。
	pub fn request_frame_now(&mut self) {
		self.frame = true;
		self.drawn = None;
	}

	/// 描き始めたことを記録する。
	pub fn start_frame(&mut self) {
		self.frame = false;
		self.drawn = Some(Instant::now());
	}

	/// `delay` の後に起こすよう予約する。前の予約は置き換え、`None` なら取り消す。
	pub fn wake_after(&mut self, delay: Option<Duration>) {
		self.wake = delay.map(|delay| Instant::now() + delay);
	}

	/// 起こす時刻になっていれば、予約を消して `true` を返す。
	pub fn take_wake(&mut self) -> bool {
		self.wake.take_if(|at| *at <= Instant::now()).is_some()
	}

	/// 今すぐ描いてよいかを返す。
	pub fn is_frame_due(&self) -> bool {
		self.frame
			&& self
				.drawn
				.is_none_or(|drawn| drawn + self.interval <= Instant::now())
	}

	/// 次に処理が必要な時刻を返す。`visible` でない間は描かない。
	pub fn next(&self, visible: bool) -> Option<Instant> {
		let now = Instant::now();
		// 時刻の来た描画は画面側に頼んであるので、ここでは待たない。
		let frame = self
			.drawn
			.filter(|_| self.frame && visible)
			.map(|drawn| drawn + self.interval)
			.filter(|at| *at > now);

		[frame, self.wake].into_iter().flatten().min()
	}
}
