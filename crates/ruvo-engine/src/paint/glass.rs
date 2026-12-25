//! OS のガラスより下の面と、手前の面に、描画命令を分ける。
//!
//! ガラスの中身と、手前の面に描いたものに重なる命令は手前に、ほかは下に置く。重ならない命令は
//! 順番を入れ替えても見た目が変わらないので、後のガラスの背景は下の面に残り、ぼかして見える。

use ruvo_platform::{Command, PathSegment, Point, Rect, Transform, VectorPath};

use super::overlay::bounds;

/// 分けている途中の2つの面。
#[derive(Default)]
pub struct Layers {
	/// ここより前の命令は分け終えた。
	done: usize,
	main: Vec<Command>,
	top: Vec<Command>,
	/// 手前の面が使っている範囲。
	occupied: Vec<Rect>,
	transforms: Vec<Transform>,
	clips: Vec<Rect>,
}

/// 点を囲む四角形。
fn around(points: impl Iterator<Item = Point>) -> Rect {
	let (mut left, mut top) = (f32::INFINITY, f32::INFINITY);
	let (mut right, mut bottom) = (f32::NEG_INFINITY, f32::NEG_INFINITY);

	for point in points {
		left = left.min(point.x);
		top = top.min(point.y);
		right = right.max(point.x);
		bottom = bottom.max(point.y);
	}

	Rect::new(left, top, (right - left).max(0.0), (bottom - top).max(0.0))
}

/// 線と曲線の制御点を囲む四角形を、`reach` だけ広げる。
fn path_bounds(path: &VectorPath, reach: f32) -> Rect {
	let rect = around(path.0.iter().flat_map(|segment| {
		let points = match *segment {
			PathSegment::Move(a) | PathSegment::Line(a) => [Some(a), None, None],
			PathSegment::Quad(a, b) => [Some(a), Some(b), None],
			PathSegment::Cubic(a, b, c) => [Some(a), Some(b), Some(c)],
			PathSegment::Close => [None, None, None],
		};

		points.into_iter().flatten()
	}));

	Rect::new(
		rect.x - reach,
		rect.y - reach,
		rect.width + reach * 2.0,
		rect.height + reach * 2.0,
	)
}

/// 描く命令が塗る範囲を、おおよそ返す。影は、ぼかしを含めない。
fn drawn(command: &Command) -> Option<Rect> {
	Some(match command {
		Command::Fill { shape, .. }
		| Command::Shadow { shape, .. }
		| Command::Backdrop { shape, .. } => shape.rect,
		Command::Ring { outer, .. } => outer.rect,
		Command::Quad { points, .. } => around(points.iter().copied()),
		Command::Path { path, .. } => path_bounds(path, 0.0),
		Command::Stroke { path, stroke, .. } => path_bounds(path, stroke.width),
		Command::Glyphs(run) => {
			let size = run.font_size;
			let rect = around(run.glyphs.iter().map(|glyph| Point {
				x: glyph.x,
				y: glyph.y,
			}));

			Rect::new(rect.x, rect.y - size, rect.width + size, size * 1.5)
		}
		Command::Text(run) => {
			let size = run.style.size;
			let width = size * run.text.chars().count() as f32;

			Rect::new(run.origin.x, run.origin.y - size, width, size * 1.5)
		}
		Command::Image { clip, .. } => clip.rect,
		Command::PushClip(_)
		| Command::PopClip
		| Command::PushOpacity(_)
		| Command::PopOpacity
		| Command::PushFilter(_)
		| Command::PopFilter
		| Command::PushTransform(_)
		| Command::PopTransform => return None,
	})
}

impl Layers {
	/// `rect` が手前の面の使っている範囲に重なるか。
	pub fn overlaps(&self, rect: &Rect) -> bool {
		self.occupied.iter().any(|used| {
			let both = used.intersect(rect);

			both.width > 0.0 && both.height > 0.0
		})
	}

	/// ガラスの範囲を、手前の面が使う範囲にする。
	pub fn claim(&mut self, rect: Rect) {
		self.occupied.push(rect);
	}

	/// まだ分けていない命令を分ける。`inside` はガラスの中身で、必ず手前に置く。
	pub fn route(&mut self, commands: &[Command], inside: bool) {
		for command in &commands[self.done..] {
			let Some(rect) = drawn(command) else {
				self.state(command);
				continue;
			};
			let transform = self.transforms.last().copied().unwrap_or_default();
			let mut rect = bounds(&transform, rect);

			if let Some(clip) = self.clips.last() {
				rect = rect.intersect(clip);
			}

			if inside || self.overlaps(&rect) {
				self.occupied.push(rect);
				self.top.push(command.clone());
			} else {
				self.main.push(command.clone());
			}
		}

		self.done = commands.len();
	}

	/// 切り抜きや変形などは、両方の面に入れる。
	fn state(&mut self, command: &Command) {
		let transform = self.transforms.last().copied().unwrap_or_default();

		match command {
			Command::PushClip(shape) => {
				let rect = bounds(&transform, shape.rect);
				let rect = self
					.clips
					.last()
					.map_or(rect, |outer| outer.intersect(&rect));

				self.clips.push(rect);
			}
			Command::PopClip => {
				self.clips.pop();
			}
			Command::PushTransform(inner) => {
				self.transforms.push(transform.then_inner(inner));
			}
			Command::PopTransform => {
				self.transforms.pop();
			}
			_ => {}
		}

		self.main.push(command.clone());
		self.top.push(command.clone());
	}

	/// 下の面と手前の面の命令を返す。
	pub fn finish(self) -> (Vec<Command>, Vec<Command>) {
		let is_empty = !self.top.iter().any(|command| drawn(command).is_some());

		(self.main, if is_empty { Vec::new() } else { self.top })
	}
}
