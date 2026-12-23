//! 画像を展開するときの大きさを決める。
//!
//! 主な機能
//! - 大きすぎる画像を、縦横比を保って縮める

/// 展開した画像の、幅と高さの上限。1枚で使うメモリを約64MBまでに抑える。
pub const MAX_SIDE: u16 = 4096;

/// 上限に収まる大きさを返す。どちらかが0なら `None`。
pub fn fit(width: usize, height: usize) -> Option<(u16, u16)> {
	let longest = width.max(height);

	if width == 0 || height == 0 {
		return None;
	}

	let ratio = (f64::from(MAX_SIDE) / longest as f64).min(1.0);
	let side = |length: usize| (length as f64 * ratio).round().max(1.0) as u16;

	Some((side(width), side(height)))
}
