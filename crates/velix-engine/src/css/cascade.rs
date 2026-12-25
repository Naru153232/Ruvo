//! 要素に当てはまる宣言を集め、優先順位の順に反映してスタイルを決める。

use std::collections::HashMap;
use std::rc::Rc;

use velix_platform::Viewport;

use super::apply::{Applied, Context, apply};
use super::copy::copy_property;
use super::selector::{Element, Specificity};
use super::sheet::{Declaration, Keyframes, Rule, Sheet, parse_sheet};
use super::style::{Display, Style, TextScale};
use super::token::{Vars, expand_vars};
use super::value::Units;

/// すべてのスタイルシート。最初の1つはEngineの既定のスタイル。
pub struct StyleSet {
	default: Sheet,
	/// 届いた順。後のものほど優先する。
	sheets: Vec<Source>,
	/// 兄弟の増減で結果が変わりうるセレクターがあるか。
	pub depends_on_siblings: bool,
	/// `@container` があるか。
	pub has_containers: bool,
	/// `@media (platform: ...)` で調べるホストの名前。
	platform: String,
}

/// 1つのファイルの、元のCSSと解析した結果。
struct Source {
	id: String,
	css: String,
	sheet: Sheet,
}

/// ある時点の、アプリのルールとキーフレーム。中身は共有するので写しは小さい。
pub struct Snapshot {
	rules: Vec<Rule>,
	keyframes: Vec<Keyframes>,
}

/// 並べ替えのキー。`!important`、作者、`style` 属性、詳細度、順番。
type Priority = (bool, bool, bool, Specificity, usize);

impl Default for StyleSet {
	/// 既定のスタイルだけを持つ集まりを作る。
	fn default() -> Self {
		Self {
			default: parse_sheet(include_str!("default.css")),
			sheets: Vec::new(),
			depends_on_siblings: false,
			has_containers: false,
			platform: String::new(),
		}
	}
}

impl StyleSet {
	/// ホストの名前を覚える。起動時に一度だけ呼ぶ。
	pub fn set_platform(&mut self, name: &str) {
		self.platform = name.to_string();
	}

	/// 全ファイルを `styles` の順に置き換え、読めなかった部分の説明を返す。
	/// 中身が同じファイルは解析し直さない。
	pub fn replace(&mut self, styles: Vec<velix_protocol::Style>) -> Vec<String> {
		let mut old = std::mem::take(&mut self.sheets);
		let mut warnings = Vec::new();

		for velix_protocol::Style { id, css } in styles {
			let same = old.iter().position(|s| s.id == id && s.css == css);

			if let Some(index) = same {
				self.sheets.push(old.swap_remove(index));
				continue;
			}

			let sheet = parse_sheet(&css);

			warnings.extend(
				sheet
					.warnings
					.iter()
					.map(|warning| format!("{id}:{}: {}", warning.line, warning.message)),
			);
			self.sheets.push(Source { id, css, sheet });
		}

		self.update_flags();
		warnings
	}

	/// ファイルを取り除く。1つでもあったかを返す。
	pub fn remove(&mut self, ids: &[String]) -> bool {
		let before = self.sheets.len();

		self.sheets.retain(|source| !ids.contains(&source.id));
		self.update_flags();
		self.sheets.len() != before
	}

	/// いまのルールとキーフレームを控える。
	pub fn snapshot(&self) -> Snapshot {
		let sheets = || self.sheets.iter().map(|source| &source.sheet);

		Snapshot {
			rules: sheets().flat_map(|sheet| &sheet.rules).cloned().collect(),
			keyframes: (sheets().flat_map(|sheet| &sheet.keyframes))
				.cloned()
				.collect(),
		}
	}

	/// 控えた時点から変わったルールを、変わる前と後の両方とも返す。
	/// キーフレームが変わったときは、使う要素をルールから決められないので `None`。
	///
	/// 前後の同じ部分を除いた残りをすべて返す。残りの外側では順番の関係が変わらない。
	pub fn changed_since(&self, before: &Snapshot) -> Option<Vec<Rule>> {
		let now = self.snapshot();

		if now.keyframes != before.keyframes {
			return None;
		}

		let start = (before.rules.iter().zip(&now.rules))
			.take_while(|(old, new)| old == new)
			.count();
		let (old, new) = (&before.rules[start..], &now.rules[start..]);
		let end = (old.iter().rev().zip(new.iter().rev()))
			.take_while(|(old, new)| old == new)
			.count();

		Some([&old[..old.len() - end], &new[..new.len() - end]].concat())
	}

	/// 兄弟に依存するセレクターと、`@container` の有無を調べ直す。
	fn update_flags(&mut self) {
		self.has_containers = (self.sheets.iter())
			.flat_map(|source| &source.sheet.rules)
			.any(|rule| !rule.containers.is_empty());
		self.depends_on_siblings = self
			.sheets
			.iter()
			.flat_map(|source| &source.sheet.rules)
			.flat_map(|rule| rule.selectors.iter())
			.any(|selector| selector.depends_on_siblings());
	}

	/// 名前の一致する `@keyframes` を返す。後から書いたものが優先する。
	pub fn keyframes(&self, name: &str) -> Option<&Keyframes> {
		self.sheets
			.iter()
			.rev()
			.flat_map(|source| source.sheet.keyframes.iter().rev())
			.chain(&self.default.keyframes)
			.find(|keyframes| &*keyframes.name == name)
	}

	/// 要素のスタイルを計算する。`hints` は属性で書いた大きさで、アプリのどの CSS よりも弱い。
	pub fn compute<E: Element>(
		&self,
		element: E,
		hints: &[Declaration],
		inline: &Rc<[Declaration]>,
		parent: &Style,
		root_font_size: Option<f32>,
		viewport: &Viewport,
	) -> Style {
		let declarations = self.collect(element, hints, inline, viewport);

		compute_style(&declarations, parent, root_font_size, viewport)
	}

	/// 当てはまる宣言を、優先度の低い順に集める。
	fn collect<'a, E: Element>(
		&'a self,
		element: E,
		hints: &'a [Declaration],
		inline: &'a Rc<[Declaration]>,
		viewport: &Viewport,
	) -> Vec<&'a Declaration> {
		let sheets = std::iter::once((false, &self.default))
			.chain(self.sheets.iter().map(|source| (true, &source.sheet)));
		let rules = sheets.flat_map(|(author, sheet)| sheet.rules.iter().map(move |r| (author, r)));
		let mut found: Vec<(Priority, &Declaration)> = Vec::new();

		for (order, (author, rule)) in rules.enumerate() {
			let specificity = rule
				.selectors
				.iter()
				.filter(|selector| selector.matches(element))
				.map(|selector| selector.specificity)
				.max();
			let Some(specificity) = specificity else {
				continue;
			};

			let applies = rule
				.media
				.iter()
				.all(|media| media.matches(viewport, &self.platform))
				&& (rule.containers.iter()).all(|query| query.matches(element, viewport));

			if applies {
				found.extend(rule.declarations.iter().map(|declaration| {
					let priority = (declaration.important, author, false, specificity, order);

					(priority, declaration)
				}));
			}
		}

		found.extend(hints.iter().map(|declaration| {
			let priority = (false, true, false, (0, 0, 0), 0);

			(priority, declaration)
		}));

		found.extend(inline.iter().map(|declaration| {
			let priority = (declaration.important, true, true, (0, 0, 0), usize::MAX);

			(priority, declaration)
		}));

		// 既定の `view` は縦並びだが、アプリが `display` を書いたらCSSの初期値の横並びに戻す。
		if found
			.iter()
			.any(|item| item.0.1 && &*item.1.name == "display")
		{
			found.retain(|item| &*item.1.name != "flex-direction" || item.0.1);
		}

		// 同じ優先度の宣言は書いた順を保つ。
		found.sort_by_key(|(priority, _)| *priority);
		found
			.into_iter()
			.map(|(_, declaration)| declaration)
			.collect()
	}
}

/// 並べ替え済みの宣言からスタイルを作る。
fn compute_style(
	declarations: &[&Declaration],
	parent: &Style,
	root_font_size: Option<f32>,
	viewport: &Viewport,
) -> Style {
	let mut style = Style::inherit(parent);

	style.text.vars = compute_vars(declarations, &parent.text.vars);
	style.text.scale = TextScale::new(viewport.font_scale);
	// `em` は文字の大きさに、`currentColor` は文字の色に、`flex-direction` は `display` に
	// 依存するので、先に反映する。
	let (first, rest): (Vec<&Declaration>, Vec<&Declaration>) = declarations
		.iter()
		.copied()
		.filter(|declaration| !declaration.name.starts_with("--"))
		.partition(|d| matches!(&*d.name, "font-size" | "color" | "display" | "direction"));

	for declaration in &first {
		apply_one(&mut style, declaration, parent, root_font_size, viewport);
	}

	if let Some(factor) = style.text.line_height_factor {
		style.text.font.line_height = Some(factor * style.text.font.size);
	}

	for declaration in &rest {
		apply_one(&mut style, declaration, parent, root_font_size, viewport);
	}

	style.motion.resolve();

	if !style.motion.animations.is_empty() {
		style.motion.important = (declarations.iter())
			.filter(|declaration| declaration.important)
			.map(|declaration| declaration.name.clone())
			.collect();
	}

	if style.layout.display == Display::None {
		style.motion = Default::default();
	}

	style
}

/// 宣言を1つ反映する。
///
/// 変数を展開できない宣言と、展開した値が読めない宣言は、CSSの仕様どおり `unset` と同じにする。
/// 使えない値だとわかるのは優先する宣言を選んだ後なので、弱い宣言の値には戻さない。
pub fn apply_one(
	style: &mut Style,
	declaration: &Declaration,
	parent: &Style,
	root_font_size: Option<f32>,
	viewport: &Viewport,
) {
	let expanded;
	let value = if declaration.has_var {
		match expand_vars(&declaration.value, &style.text.vars) {
			Some(value) => {
				expanded = value;
				&expanded
			}
			None => {
				copy_property(style, &declaration.name, &Style::inherit(parent));
				return;
			}
		}
	} else {
		&declaration.value
	};
	let font_size = style.text.font.size;
	let cx = Context {
		units: Units {
			font_size,
			root_font_size: root_font_size.unwrap_or(font_size),
			viewport,
		},
		parent,
	};

	if !declaration.has_var {
		// 読めるかは解析のときに確かめたので、写しを作らずに直接書き換える。
		apply(style, &declaration.name, value, &cx);
		return;
	}

	// 変数を展開した値は読めないこともあるので、読めたときだけ使う。
	let mut next = style.clone();

	if apply(&mut next, &declaration.name, value, &cx) == Applied::Yes {
		*style = next;
	} else {
		copy_property(style, &declaration.name, &Style::inherit(parent));
	}
}

/// 親の変数に、この要素の変数を重ねる。なければ親と共有する。
fn compute_vars(declarations: &[&Declaration], parent: &Vars) -> Vars {
	let own: Vec<_> = declarations
		.iter()
		.filter(|declaration| declaration.name.starts_with("--"))
		.collect();

	if own.is_empty() {
		return parent.clone();
	}

	let mut vars: HashMap<_, _> = (**parent).clone();

	for declaration in &own {
		vars.insert(declaration.name.clone(), declaration.value.clone());
	}

	// 他の変数への参照は、CSSの仕様どおり、宣言した要素で展開してから子に継承する。
	let all: Vars = Rc::new(vars.clone());

	for declaration in own.iter().filter(|declaration| declaration.has_var) {
		match expand_vars(&declaration.value, &all) {
			Some(value) => vars.insert(declaration.name.clone(), value),
			None => vars.remove(&declaration.name),
		};
	}

	Rc::new(vars)
}
