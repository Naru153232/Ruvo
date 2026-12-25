//! JSXに書いた `svg` 要素を、画像と同じ方法で描く。
//!
//! 中の `path` などは配置に加えず、`svg` ごとに1つのSVG文書へまとめる。文書はホストの
//! SVGの処理(ブラウザ、または `velix-svg`)に渡す。npmのアイコン部品もこの経路で描く。

use std::collections::BTreeMap;
use std::fmt::Write;
use std::rc::Rc;

use serde_json::Value;
use velix_platform::{
	Color, JsEngine, LogLevel, NodeId, Platform, Size, TextSystem, VectorImage, Viewport,
};

use crate::css::cascade::apply_one;
use crate::css::sheet::{Declaration, parse_inline};
use crate::css::style::Style;
use crate::css::token::Vars;
use crate::engine::Engine;
use crate::tree::{Content, ElementData, ImageState, Node, Tree};

/// `svg` の中に置く要素。`text` はVelixの部品と同じ名前なので、`svg` の中でだけ加える。
const PARTS: [&str; 28] = [
	"g",
	"path",
	"circle",
	"rect",
	"line",
	"polyline",
	"polygon",
	"ellipse",
	"defs",
	"clipPath",
	"linearGradient",
	"radialGradient",
	"stop",
	"use",
	"symbol",
	"mask",
	"pattern",
	"marker",
	"tspan",
	"title",
	"desc",
	"filter",
	"feBlend",
	"feColorMatrix",
	"feFlood",
	"feGaussianBlur",
	"feOffset",
	"feComposite",
];

/// ハイフンでつなぐ属性。Reactの書き方では `strokeWidth` のように書く。
const PRESENTATION: [&str; 26] = [
	"fill",
	"fill-opacity",
	"fill-rule",
	"stroke",
	"stroke-width",
	"stroke-linecap",
	"stroke-linejoin",
	"stroke-miterlimit",
	"stroke-dasharray",
	"stroke-dashoffset",
	"stroke-opacity",
	"clip-path",
	"clip-rule",
	"stop-color",
	"stop-opacity",
	"vector-effect",
	"shape-rendering",
	"paint-order",
	"color-interpolation-filters",
	"flood-color",
	"flood-opacity",
	"text-anchor",
	"font-family",
	"font-size",
	"font-weight",
	"marker-end",
];

/// 大きさの指定がまったくないときの値。HTMLに合わせる。
const DEFAULT_SIZE: (f32, f32) = (300.0, 150.0);
/// まとめる要素の深さの上限。SVGを読む側の上限より小さくする。
const MAX_DEPTH: usize = 100;
/// 読み込んだ結果を覚える数。超えたら、使っていないものを捨てる。
const CACHE_LIMIT: usize = 256;

/// `svg` ごとの、最後に描画用に直した内容。
#[derive(Default)]
pub struct SvgState {
	/// 属性や子が変わったか。
	pub stale: bool,
	look: Option<Look>,
	markup: String,
}

impl SvgState {
	/// 作ったばかりの `svg` 要素。最初の描画で文書を作る。
	pub(crate) fn new() -> Self {
		Self {
			stale: true,
			..Default::default()
		}
	}
}

/// 文書の見た目を変える、CSSの値。
struct Look {
	color: Color,
	font_size: f32,
	vars: Vars,
}

impl Look {
	/// 計算済みのスタイルから取り出す。
	fn of(node: &Node) -> Self {
		let text = &node.style.text;

		Self {
			color: text.font.color,
			font_size: text.font.size,
			vars: text.vars.clone(),
		}
	}

	/// 今のスタイルと同じかを返す。変数は中身を比べず、同じ実体かだけを調べる。
	fn is_current(&self, node: &Node) -> bool {
		let text = &node.style.text;

		self.color == text.font.color
			&& self.font_size == text.font.size
			&& Rc::ptr_eq(&self.vars, &text.vars)
	}
}

/// 1つの `svg` から作った文書。
struct Document {
	markup: String,
	size: Size,
	/// `title` 要素の文。
	title: Option<String>,
}

/// `svg` か、その中だけで使う要素の名前か。
pub fn is_part(tag: &str) -> bool {
	tag == "svg" || PARTS.contains(&tag)
}

/// `svg` に書いた `style` を、共通のCSSが扱う宣言だけにする。塗りと線は文書に入れる。
pub fn layout_style(text: &str) -> String {
	// 文字の大きさは `em` の基準なので、CSSにも残す。
	let kept = declarations(text)
		.filter(|(name, _)| name.starts_with("font") || !PRESENTATION.contains(name));

	kept.map(|(name, value)| format!("{name}: {value}"))
		.collect::<Vec<_>>()
		.join("; ")
}

/// 大きさの属性を、ブラウザと同じように CSS の宣言にする。単位のない数は px とみなす。
pub fn size_hint(name: &str, value: &Value) -> Option<Declaration> {
	let length = match value {
		Value::Number(number) => format!("{number}px"),
		Value::String(text) => match text.trim().parse::<f32>() {
			Ok(number) => format!("{number}px"),
			Err(_) => text.trim().to_owned(),
		},
		_ => return None,
	};
	let (declarations, _) = parse_inline(&format!("{name}: {length}"));

	declarations
		.iter()
		.find(|declaration| &*declaration.name == name)
		.cloned()
}

/// `style` 属性を、名前と値の組に分ける。
fn declarations(text: &str) -> impl Iterator<Item = (&str, &str)> {
	text.split(';').filter_map(|declaration| {
		let (name, value) = declaration.split_once(':')?;

		Some((name.trim(), value.trim()))
	})
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 変わった `svg` を描き直す。色と文字の大きさを使うので、スタイルの計算の後に呼ぶ。
	pub(crate) fn update_svgs(&mut self) {
		let changed: Vec<NodeId> = (self.tree.svgs.iter())
			.filter(|(id, state)| needs_update(&self.tree, **id, state))
			.map(|(id, _)| *id)
			.collect();

		for id in changed {
			let node = &self.tree.nodes[&id];
			let look = Look::of(node);
			let document = document(&self.tree, node, &self.viewport);
			let state = self.tree.svgs.entry(id).or_default();

			state.stale = false;
			state.look = Some(look);

			let Some(document) = document else {
				continue;
			};

			if state.markup == document.markup {
				// 読み上げ用の文は文書に入らないので、絵が同じでも新しくする。
				let element = self.tree.get_mut(id).and_then(Node::element_mut);

				if let Some(image) = element.and_then(|element| element.image.as_mut()) {
					image.title = document.title;
				}

				continue;
			}

			state.markup.clone_from(&document.markup);
			self.show_svg(id, document);
		}
	}

	/// 文書を読んで、要素の画像を差し替える。
	fn show_svg(&mut self, node: NodeId, document: Document) {
		let Document {
			markup,
			size,
			title,
		} = document;
		let id = self.next_image;

		self.next_image += 1;

		let vector = match self.svg_cache.get(&markup) {
			Some(image) => Some(image.clone()),
			None => match self.platform.read_svg(markup.as_bytes()) {
				Some(Ok(image)) => Some(self.remember_svg(markup, image)),
				Some(Err(error)) => {
					let message = format!("svg 要素を描けません: {error}");

					return self.log(LogLevel::Error, &message);
				}
				// ブラウザは後から結果を返す。
				None if self.platform.load_image_data(id, markup.as_bytes()) => None,
				None => {
					return self.log(LogLevel::Error, "この環境では svg 要素を描けません");
				}
			},
		};
		let Some(element) = self.tree.get_mut(node).and_then(Node::element_mut) else {
			return;
		};
		let old = element.image.take();
		let resized = old.as_ref().and_then(|image| image.size) != Some(size);
		// 次の画像の用意ができるまで前の画像を見せ、色を変えたときのちらつきを防ぐ。
		let shown = old.and_then(|image| {
			let shown = image.shown;

			if shown != Some(image.id) {
				self.platform.release_image(image.id);
			}

			shown
		});

		element.image = Some(ImageState {
			id,
			source: String::new(),
			size: Some(size),
			vector,
			shown,
			title,
		});
		self.dirty = true;

		if resized {
			self.tree.mark_layout(node);
		}
	}

	/// 同じ絵柄を何度も読まないように、読んだ結果を覚える。
	fn remember_svg(&mut self, markup: String, image: VectorImage) -> Rc<VectorImage> {
		if !image.unsupported.is_empty() {
			let names = image.unsupported.join("、");
			let message = format!("svg 要素の未対応の機能を省いて表示します: {names}");

			self.log(LogLevel::Warn, &message);
		}

		if self.svg_cache.len() >= CACHE_LIMIT {
			self.svg_cache
				.retain(|_, image| Rc::strong_count(image) > 1);
		}

		let image = Rc::new(image);

		self.svg_cache.insert(markup, image.clone());
		image
	}
}

/// 文書を作り直すかを返す。別の `svg` の中にあるものは、外側の文書に含める。
fn needs_update(tree: &Tree, id: NodeId, state: &SvgState) -> bool {
	let Some(node) = tree.get(id).filter(|node| node.styled) else {
		return false;
	};
	let is_inner = (node.parent)
		.and_then(|parent| tree.get(parent))
		.is_some_and(|parent| is_part(parent.tag()));

	let is_current = (state.look.as_ref()).is_some_and(|look| look.is_current(node));

	!is_inner && (state.stale || !is_current)
}

/// `svg` の中身をまとめる。大きさがなければ `None`。
fn document(tree: &Tree, node: &Node, viewport: &Viewport) -> Option<Document> {
	let element = node.element()?;
	let writer = Writer {
		tree,
		style: &node.style,
		viewport,
	};
	let view = view_box(element);
	let size = natural_size(element, view, node.style.text.font.size)?;
	let mut attributes = writer.attributes(element);
	let mut content = String::new();

	// `width` などは決めた大きさで書き、ほかの指定は重ねない。
	for name in ["width", "height", "x", "y", "color"] {
		attributes.remove(name);
	}

	writer.children(node, element, 0, &mut content);

	// HTMLでは、一番外側の `transform` は中央を基準にする。
	if let Some(transform) = attributes.remove("transform") {
		let [x, y, width, height] = view.unwrap_or([0.0, 0.0, size.width, size.height]);
		let (x, y) = (x + width / 2.0, y + height / 2.0);

		content = format!(
			"<g transform=\"translate({x} {y}) {} translate({} {})\">{content}</g>",
			escape(&transform),
			-x,
			-y,
		);
	}

	let mut markup = format!(
		"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" color=\"{}\"",
		size.width,
		size.height,
		hex(writer.own_color(element)),
	);

	write_attributes(&attributes, &mut markup);
	let _ = write!(markup, ">{content}</svg>");

	Some(Document {
		markup,
		size,
		title: title(tree, node),
	})
}

/// 直下の `title` 要素の文を返す。
fn title(tree: &Tree, node: &Node) -> Option<String> {
	let title = (node.children.iter())
		.filter_map(|child| tree.get(*child))
		.find(|child| child.tag() == "title")?;
	let text: String = (title.children.iter())
		.filter_map(|child| match &tree.get(*child)?.content {
			Content::Text(text) => Some(text.as_str()),
			Content::Element(_) => None,
		})
		.collect();

	(!text.trim().is_empty()).then(|| text.trim().to_owned())
}

/// `viewBox` の4つの数を読む。大きさが正でなければ使わない。
fn view_box(element: &ElementData) -> Option<[f32; 4]> {
	let numbers: Vec<f32> = element
		.text("viewBox")?
		.split([' ', ',', '\t', '\n'])
		.filter(|part| !part.is_empty())
		.map(|part| part.parse().ok())
		.collect::<Option<_>>()?;
	let view: [f32; 4] = numbers.try_into().ok()?;
	let valid = view.iter().all(|value| value.is_finite()) && view[2] > 0.0 && view[3] > 0.0;

	valid.then_some(view)
}

/// CSSで大きさを決めないときの大きさ。足りない辺は `viewBox` の比から求める。
fn natural_size(element: &ElementData, view: Option<[f32; 4]>, font_size: f32) -> Option<Size> {
	let width = length(element.props.get("width"), font_size);
	let height = length(element.props.get("height"), font_size);
	let ratio = view.map(|view| view[2] / view[3]);
	let (width, height) = match (width, height, view) {
		(Some(width), Some(height), _) => (width, height),
		(Some(width), None, _) => (width, width / ratio.unwrap_or(1.0)),
		(None, Some(height), _) => (height * ratio.unwrap_or(1.0), height),
		(None, None, Some(view)) => (view[2], view[3]),
		(None, None, None) => DEFAULT_SIZE,
	};
	let valid = |value: f32| value.is_finite() && value > 0.0;

	(valid(width) && valid(height)).then_some(Size { width, height })
}

/// 属性の長さをpxにする。割合は親の大きさが必要なので使わない。
fn length(value: Option<&Value>, font_size: f32) -> Option<f32> {
	/// `rem` の基準。
	const ROOT_FONT_SIZE: f32 = 16.0;

	let text = match value? {
		Value::Number(number) => return number.as_f64().map(|number| number as f32),
		Value::String(text) => text.trim(),
		_ => return None,
	};
	let (number, unit) = [
		("rem", ROOT_FONT_SIZE),
		("em", font_size),
		("px", 1.0),
		("", 1.0),
	]
	.into_iter()
	.find_map(|(suffix, unit)| Some((text.strip_suffix(suffix)?, unit)))?;

	number
		.trim()
		.parse::<f32>()
		.ok()
		.map(|number| number * unit)
}

/// 要素を文書の文字列にする道具。
struct Writer<'a> {
	tree: &'a Tree,
	/// 一番外側の `svg` のスタイル。CSSの変数を引くのに使う。
	style: &'a Style,
	viewport: &'a Viewport,
}

impl Writer<'_> {
	/// `currentColor` が指す色。`color` 属性があればCSSより優先する。
	fn own_color(&self, element: &ElementData) -> Color {
		let given = element.text("color").map(str::trim);

		match given {
			Some(value) if !value.is_empty() && !value.eq_ignore_ascii_case("currentcolor") => {
				self.css_color(value)
			}
			_ => self.style.text.font.color,
		}
	}

	/// CSSの色を読む。読めなければ、文字の色にする。
	fn css_color(&self, value: &str) -> Color {
		let (declarations, _) = parse_inline(&format!("color: {value}"));
		let mut style = self.style.clone();

		for declaration in declarations.iter() {
			apply_one(&mut style, declaration, self.style, None, self.viewport);
		}

		style.text.font.color
	}

	/// 子の要素を順に書く。文字列で渡された中身は、その後ろに加える。
	fn children(&self, node: &Node, element: &ElementData, depth: usize, out: &mut String) {
		if depth < MAX_DEPTH {
			for child in &node.children {
				if let Some(child) = self.tree.get(*child) {
					self.node(child, node.tag(), depth + 1, out);
				}
			}
		}

		let raw = ["innerHTML", "dangerouslySetInnerHTML"];

		if let Some(text) = raw.iter().find_map(|name| element.text(name)) {
			out.push_str(text);
		}
	}

	/// 1つのノードを書く。`svg` の外の部品と、読み上げ用の文は省く。
	fn node(&self, node: &Node, parent: &str, depth: usize, out: &mut String) {
		let element = match &node.content {
			Content::Text(text) if matches!(parent, "text" | "tspan") => {
				return out.push_str(&escape(text));
			}
			Content::Text(_) => return,
			Content::Element(element) => element,
		};
		let tag = &*element.tag;

		if !(is_part(tag) || tag == "text") || matches!(tag, "title" | "desc") {
			return;
		}

		let _ = write!(out, "<{tag}");

		write_attributes(&self.attributes(element), out);
		out.push('>');
		self.children(node, element, depth, out);
		let _ = write!(out, "</{tag}>");
	}

	/// 属性を集める。同じ文書が同じ文字列になるように、名前の順に並べる。
	fn attributes(&self, element: &ElementData) -> BTreeMap<String, String> {
		let mut found = BTreeMap::new();

		for (name, value) in &element.props {
			let Some(name) = attribute_name(name) else {
				continue;
			};
			let value = match value {
				Value::String(text) => text.clone(),
				Value::Number(number) => number.to_string(),
				_ => continue,
			};

			found.insert(name, self.value(value));
		}

		// `style` の塗りと線は、同じ名前の属性より優先する。
		for (name, value) in declarations(element.text("style").unwrap_or_default()) {
			if PRESENTATION.contains(&name) {
				found.insert(name.to_owned(), self.value(value.to_owned()));
			}
		}

		found
	}

	/// SVGの処理が読めない、CSSの変数や新しい色の書き方を、普通の色に直す。
	fn value(&self, value: String) -> String {
		let is_css = ["var(", "oklch(", "oklab(", "lch(", "lab(", "color-mix("]
			.iter()
			.any(|function| value.trim_start().starts_with(function));

		match is_css {
			true => hex(self.css_color(&value)),
			false => value,
		}
	}
}

/// 文書に書く属性名にする。画面の部品としての属性は `None`。
fn attribute_name(name: &str) -> Option<String> {
	let is_valid = name.starts_with(|c: char| c.is_ascii_alphabetic())
		&& name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
	let is_ours = name.starts_with("aria-")
		|| name.starts_with("data-")
		|| name.starts_with("velix")
		|| name.starts_with("xmlns")
		|| matches!(
			name,
			"class"
				| "style"
				| "title"
				| "role"
				| "version"
				| "disabled"
				| "innerHTML"
				| "dangerouslySetInnerHTML"
		);

	// 名前空間の宣言が要らない新しい書き方にそろえる。
	if matches!(name, "xlinkHref" | "xlink:href") {
		return Some("href".to_owned());
	}

	if !is_valid || is_ours {
		return None;
	}

	let mut hyphenated = String::new();

	for c in name.chars() {
		if c.is_ascii_uppercase() {
			hyphenated.push('-');
		}

		hyphenated.push(c.to_ascii_lowercase());
	}

	// `viewBox` や `gradientUnits` は、もともと大文字を含む名前。
	Some(match PRESENTATION.contains(&hyphenated.as_str()) {
		true => hyphenated,
		false => name.to_owned(),
	})
}

/// 属性を書く。
fn write_attributes(attributes: &BTreeMap<String, String>, out: &mut String) {
	for (name, value) in attributes {
		let _ = write!(out, " {name}=\"{}\"", escape(value));
	}
}

/// XMLの特別な文字を置き換える。
fn escape(text: &str) -> String {
	text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
}

/// 色を `#rrggbbaa` にする。
fn hex(color: Color) -> String {
	let [r, g, b, a] = color.to_rgba8();

	format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
}
