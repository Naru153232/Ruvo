//! 展開した画像と、その大きさの決定。
//!
//! 主な機能
//! - 大きすぎる画像を、縦横比を保って縮める

use velix_platform::Size;

/// 展開した画像の、幅と高さの上限。1枚で使うメモリを約64MBまでに抑える。
pub const MAX_SIDE: u16 = 4096;

/// 展開した画像。
pub struct Picture {
	pub width: u16,
	pub height: u16,
	/// RGBA8（アルファ乗算済み）の画素。
	pub pixels: Vec<u8>,
	/// 縮める前の大きさ。配置にはこちらを使う。
	pub size: Size,
}

/// 上限に収まる大きさを返す。どちらかが0なら `None`。
pub fn fit(width: u32, height: u32) -> Option<(u16, u16)> {
	if width == 0 || height == 0 {
		return None;
	}

	let ratio = (f64::from(MAX_SIDE) / f64::from(width.max(height))).min(1.0);
	let side = |length: u32| (f64::from(length) * ratio).round().max(1.0) as u16;

	Some((side(width), side(height)))
}
