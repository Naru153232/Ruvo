//! 描画命令。何を描くかだけを表し、GPU、CPU、Canvas 2Dなどの描き方には依存しない。
//!
//! 座標は論理ピクセル。描画側は [`Scene::scale`] を掛けて物理ピクセルにする。
//! `Push*` は対応する `Pop*` まで効き、必ず対になる。

use std::sync::Arc;

use crate::{Color, ImageId, Point, Rect, RoundedRect, Size, TextStyle, Transform};

/// 1画面分の描画命令。
#[derive(Debug, Clone, Default)]
pub struct Scene {
	pub size: Size,
	pub scale: f32,
	/// 最初に描画面全体を塗る色。
	pub background: Color,
	pub commands: Vec<Command>,
}

/// 描画命令で表した画像。大きさを変えてもぼけない。
#[derive(Debug, Clone)]
pub struct VectorImage {
	/// 命令の座標の範囲。左上が原点。
	pub size: Size,
	pub commands: Vec<Command>,
	/// 元のファイルで使われていて、描かなかった機能の名前。
	pub unsupported: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
	Fill {
		shape: RoundedRect,
		brush: Brush,
	},
	/// 四辺の色が同じ枠線。`outer` の内側かつ `inner` の外側を塗る。
	Ring {
		outer: RoundedRect,
		inner: RoundedRect,
		color: Color,
	},
	/// 凸四角形。辺ごとに色が違う枠線に使う。
	Quad {
		points: [Point; 4],
		color: Color,
	},
	/// ぼかした影。`blur` はCSSの値で、標準偏差はその半分。`cutout` の内側には描かない。
	Shadow {
		shape: RoundedRect,
		blur: f32,
		color: Color,
		cutout: Option<RoundedRect>,
	},
	/// 字形まで決まった文字。フォントを読めるプラットフォームの [`TextSystem`] が作る。
	///
	/// [`TextSystem`]: crate::TextSystem
	Glyphs(GlyphRun),
	/// 文字列のままの1行。字形をOSやブラウザに任せる [`TextSystem`] が作る。
	///
	/// [`TextSystem`]: crate::TextSystem
	Text(TextRun),
	/// 画像全体を `rect` に合わせ、`clip` の内側だけを描く。
	Image {
		id: ImageId,
		rect: Rect,
		clip: RoundedRect,
	},
	PushClip(RoundedRect),
	PopClip,
	/// ここから対応する [`Command::PopOpacity`] までを1枚にまとめ、半透明にする。
	PushOpacity(f32),
	PopOpacity,
	/// 外側の変形の内側に重ねる。
	PushTransform(Transform),
	PopTransform,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Brush {
	Solid(Color),
	/// `from` から `to` への線形グラデーション。位置は0から1の昇順。
	Linear {
		from: Point,
		to: Point,
		stops: Vec<(f32, Color)>,
	},
}

/// 同じフォントと色の、位置が決まった字形の並び。
#[derive(Debug, Clone, PartialEq)]
pub struct GlyphRun {
	pub font: FontData,
	pub font_size: f32,
	pub color: Color,
	/// 可変フォントの正規化した座標(2.14固定小数点)。
	pub coords: Arc<[i16]>,
	/// 斜体のないフォントを傾ける角度(度)。正の値で文字の上側が右へ寄る。
	pub skew: f32,
	/// 太字のないフォントを太らせるか。
	pub embolden: bool,
	/// 字形の基線の左端の位置。
	pub glyphs: Vec<Glyph>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glyph {
	pub id: u32,
	pub x: f32,
	pub y: f32,
}

/// フォントファイルの中身。描画側は `id` と `index` をキャッシュのキーに使える。
#[derive(Clone)]
pub struct FontData {
	pub id: u64,
	/// フォントコレクションの中の番号。
	pub index: u32,
	pub bytes: Arc<dyn AsRef<[u8]> + Send + Sync>,
}

impl PartialEq for FontData {
	/// 番号が同じなら中身も同じなので、大きなファイルは比べない。
	fn eq(&self, other: &Self) -> bool {
		(self.id, self.index) == (other.id, other.index)
	}
}

impl std::fmt::Debug for FontData {
	/// ファイルの中身は大きいので番号だけを表示する。
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "FontData({}, {})", self.id, self.index)
	}
}

/// 同じ書式の1行分の文字列。
#[derive(Debug, Clone, PartialEq)]
pub struct TextRun {
	pub text: String,
	pub style: TextStyle,
	/// 基線の左端の位置。
	pub origin: Point,
}
