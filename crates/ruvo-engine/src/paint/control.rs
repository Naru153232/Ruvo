//! `data-control` を持つ要素を、OS の操作部品にする。
//!
//! OS の部品は描画面より常に手前に出る。後から描いたものに隠れる部品、傾いた部品、アプリの CSS が
//! 形を変えた部品は、要素の中身を Ruvo が描く。どちらになっても配置は変わらない。

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use ruvo_platform::{
	Color, Command, Control, ControlKind, NodeId, Overlay, OverlayContent, Projection, Rect,
	Transform,
};
use serde::Deserialize;

use super::Painter;
use super::extent::drawn;
use super::overlay::bounds;
use crate::css::style::Style;
use crate::css::token::{expand_vars, tokenize};
use crate::css::value;
use crate::tree::Node;

/// 重なりとみなす長さ。隣の部品の、文字の範囲の見積もりのずれを許す。
const TOUCH: f32 = 1.0;
/// 端より先へ引いたときの伸びは許し、それより大きい拡大や縮小は Ruvo が描く。
const SCALE: std::ops::RangeInclusive<f32> = 0.9..=1.1;

/// SDK が `data-control` に書く JSON。
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Spec {
	kind: String,
	variant: String,
	value: Option<f32>,
	text: String,
	placeholder: String,
	min: String,
	max: String,
	step: Option<u8>,
	items: Vec<String>,
	at_min: bool,
	at_max: bool,
	disabled: bool,
	tint: Option<String>,
	track: Option<String>,
	thumb: Option<String>,
}

/// 置いた部品。
struct Placed {
	node: NodeId,
	/// 重ねる表示の一覧での位置。
	overlay: usize,
	/// これより後の命令は、部品より手前に描く。
	end: usize,
}

/// 描いている間に集めた部品。
#[derive(Default)]
pub struct Controls<'a> {
	/// アプリの CSS が見た目を変えるクラス。
	pub restyled: Option<&'a HashSet<Rc<str>>>,
	/// 前に描いたときに隠れていた部品。Ruvo が描く。
	pub covered: BTreeSet<NodeId>,
	/// 効果を掛けている祖先の数。
	pub filters: usize,
	placed: Vec<Placed>,
}

impl<'a> Controls<'a> {
	/// アプリの CSS が変えるクラスと、前に隠れていた部品から作る。
	pub fn new(restyled: &'a HashSet<Rc<str>>, covered: BTreeSet<NodeId>) -> Self {
		Self {
			restyled: Some(restyled),
			covered,
			..Self::default()
		}
	}
}

/// 部品の見た目を決めるクラス。
fn parts(kind: ControlKind) -> &'static [&'static str] {
	match kind {
		ControlKind::Switch => &["ruvo-switch-mark", "ruvo-switch-knob"],
		ControlKind::Checkbox => &["ruvo-checkbox-mark", "ruvo-checkbox-knob"],
		ControlKind::Radio => &["ruvo-radio-mark", "ruvo-radio-knob"],
		ControlKind::Slider => &["ruvo-slider-track", "ruvo-slider-fill", "ruvo-slider-thumb"],
		ControlKind::Progress => &["ruvo-progress", "ruvo-progress-bar"],
		ControlKind::Spinner => &["ruvo-spinner"],
		ControlKind::Segments => &["ruvo-segments", "ruvo-segment", "ruvo-segments-thumb"],
		ControlKind::Stepper => &["ruvo-stepper", "ruvo-stepper-button"],
		ControlKind::Pages => &["ruvo-page-dots", "ruvo-page-dot"],
		ControlKind::Wheel => &["ruvo-wheel", "ruvo-wheel-item"],
		ControlKind::Date | ControlKind::Time | ControlKind::DateTime | ControlKind::Days => {
			&["ruvo-calendar", "ruvo-calendar-day"]
		}
		ControlKind::Color => &["ruvo-color-well"],
		ControlKind::Select => &["ruvo-select-trigger"],
		ControlKind::Gauge => &["ruvo-gauge"],
		ControlKind::Ring => &["ruvo-ring"],
		ControlKind::Button => &["ruvo-system-button"],
		ControlKind::Combo => &["ruvo-combo", "ruvo-combo-input"],
		ControlKind::Search => &["ruvo-search", "ruvo-search-box", "ruvo-search-input"],
		ControlKind::Rating => &["ruvo-rating", "ruvo-rating-star"],
		ControlKind::Paste => &["ruvo-paste-button"],
	}
}

/// 色を読む。`var()` と `currentColor` は、要素の値を使う。読めなければ `Err`。
fn color(text: Option<&str>, style: &Style) -> Result<Option<Color>, ()> {
	let Some(text) = text else {
		return Ok(None);
	};
	let tokens = tokenize(text)
		.and_then(|tokens| expand_vars(&tokens, &style.text.vars))
		.ok_or(())?;

	match &tokens[..] {
		[token] => value::color(token, style.text.visible_color())
			.map(Some)
			.ok_or(()),
		_ => Err(()),
	}
}

/// 要素の指定を読む。知らない種類や読めない色なら None。
fn read(text: &str, style: &Style, opacity: f32) -> Option<Control> {
	let spec: Spec = serde_json::from_str(text).ok()?;
	let color = |text: &Option<String>| color(text.as_deref(), style).ok();

	Some(Control {
		kind: ControlKind::parse(&spec.kind)?,
		variant: spec.variant,
		value: spec.value.filter(|value| value.is_finite()),
		text: spec.text,
		placeholder: spec.placeholder,
		min: spec.min,
		max: spec.max,
		step: spec.step.unwrap_or(1).max(1),
		items: spec.items,
		at_min: spec.at_min,
		at_max: spec.at_max,
		disabled: spec.disabled,
		opacity,
		tint: color(&spec.tint)?,
		track: color(&spec.track)?,
		thumb: color(&spec.thumb)?,
	})
}

/// 傾きも大きな拡大もない変形かを返す。
fn is_upright(transform: &Projection) -> bool {
	transform
		.affine()
		.is_some_and(|Transform([a, b, c, d, ..])| {
			b.abs() < 1e-3 && c.abs() < 1e-3 && SCALE.contains(&a) && SCALE.contains(&d)
		})
}

/// 二つの範囲が、無視できない広さで重なるかを返す。
fn touches(a: &Rect, b: &Rect) -> bool {
	let both = a.intersect(b);

	both.width > TOUCH && both.height > TOUCH
}

impl Painter<'_> {
	/// `data-control` を持つ要素に OS の部品を重ね、要素の中身を描かなくてよいかを返す。
	pub(super) fn control(&mut self, id: NodeId, node: &Node, style: &Style, rect: Rect) -> bool {
		let Some(text) = node
			.element()
			.and_then(|element| element.text("data-control"))
		else {
			return false;
		};

		if style.text.hidden || self.controls.filters > 0 || !is_upright(&self.overlays.transform())
		{
			return false;
		}

		let Some(control) = read(text, style, self.overlays.alpha()) else {
			return false;
		};
		let is_restyled = self.controls.restyled.is_some_and(|classes| {
			(parts(control.kind).iter()).any(|part| classes.contains(*part))
		});

		if is_restyled {
			return false;
		}

		let screen = Rect::new(0.0, 0.0, self.viewport.width, self.viewport.height);
		let overlay = self.overlays.len();
		let shown = (self.overlays).add(id, OverlayContent::Control(control), rect, screen);

		self.controls.placed.push(Placed {
			node: id,
			overlay,
			end: self.commands.len(),
		});

		// 画面の外の部品は、どちらでも描かない。
		!(shown && self.controls.covered.contains(&id))
	}

	/// 中身を Ruvo が描き終えた部品の、終わりの位置を直す。
	pub(super) fn control_drawn(&mut self, id: NodeId) {
		if let Some(placed) = (self.controls.placed.iter_mut().rev()).find(|item| item.node == id) {
			placed.end = self.commands.len();
		}
	}
}

/// 後から描いたものに隠れる部品の表示を消し、その番号を返す。
pub(super) fn hide_covered(
	controls: &Controls<'_>,
	commands: &[Command],
	overlays: &mut [Overlay],
) -> BTreeSet<NodeId> {
	let mut covered = BTreeSet::new();

	if controls.placed.is_empty() {
		return covered;
	}

	for placed in &controls.placed {
		let clip = overlays[placed.overlay].clip;
		// 固定の要素に隠れるものは、一覧を作るときに見えなくなっている。
		let is_shown = clip.width > 0.0 && clip.height > 0.0;
		let under_glass = (overlays[placed.overlay + 1..].iter()).any(|other| {
			matches!(other.content, OverlayContent::Glass { .. }) && touches(&other.clip, &clip)
		});

		if is_shown && (!overlays[placed.overlay].visible || under_glass) {
			covered.insert(placed.node);
		}
	}

	let first = controls.placed.iter().map(|placed| placed.end).min();
	let mut transforms: Vec<Projection> = vec![Transform::IDENTITY.into()];
	let mut clips: Vec<Rect> = Vec::new();

	for (index, command) in commands.iter().enumerate() {
		let transform = transforms[transforms.len() - 1];

		match command {
			Command::PushTransform(inner) => {
				transforms.push(transform.then_inner(&(*inner).into()));
			}
			Command::PushProjection { matrix, .. } => {
				transforms.push(transform.then_inner(matrix));
			}
			Command::PopTransform | Command::PopProjection if transforms.len() > 1 => {
				transforms.pop();
			}
			Command::PushClip(shape) => {
				let rect = bounds(&transform, shape.rect);

				clips.push(clips.last().map_or(rect, |outer| outer.intersect(&rect)));
			}
			Command::PopClip => {
				clips.pop();
			}
			_ => {}
		}

		if Some(index) < first {
			continue;
		}

		let Some(rect) = drawn(command) else {
			continue;
		};
		let rect = bounds(&transform, rect);
		let rect = clips.last().map_or(rect, |clip| clip.intersect(&rect));

		for placed in controls.placed.iter().filter(|placed| placed.end <= index) {
			if touches(&overlays[placed.overlay].clip, &rect) {
				covered.insert(placed.node);
			}
		}
	}

	for placed in &controls.placed {
		if covered.contains(&placed.node) {
			overlays[placed.overlay].visible = false;
		}
	}

	covered
}
