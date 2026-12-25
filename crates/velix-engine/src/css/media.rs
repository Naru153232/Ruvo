//! `@media` の条件。画面の状態が変わるたびに評価し直す。

use velix_platform::{ColorScheme, Viewport};

use super::apply::single;
use super::token::Tok;
use super::value::Units;

/// コンマで区切った条件。どれか1つを満たせば成り立つ。
#[derive(Debug, Clone, PartialEq)]
pub struct Media(Vec<Condition>);

/// 組み合わせた条件。
#[derive(Debug, Clone, PartialEq)]
enum Condition {
	/// 読めなかった条件。`not` を付けても成り立たない。
	Unknown,
	Feature(Feature),
	Not(Box<Condition>),
	/// すべて満たす必要がある。
	All(Vec<Condition>),
	/// どれか1つを満たせばよい。
	Any(Vec<Condition>),
}

#[derive(Debug, Clone, PartialEq)]
enum Feature {
	/// `screen` と `all`。
	Always,
	Never,
	Width(Compare, f32),
	Height(Compare, f32),
	Landscape(bool),
	Dark(bool),
	ReducedMotion(bool),
	HighContrast(bool),
	Platform(PlatformQuery),
}

/// 画面の大きさを左に置いた比べ方。
#[derive(Debug, Clone, Copy, PartialEq)]
enum Compare {
	Less,
	AtMost,
	Equal,
	AtLeast,
	More,
}

impl Compare {
	/// 値の並びの先頭にある記号を読み、残りと一緒に返す。
	fn parse(tokens: &[Tok]) -> Option<(Self, &[Tok])> {
		Some(match tokens {
			[Tok::Delim('<'), Tok::Delim('='), rest @ ..] => (Self::AtMost, rest),
			[Tok::Delim('>'), Tok::Delim('='), rest @ ..] => (Self::AtLeast, rest),
			[Tok::Delim('<'), rest @ ..] => (Self::Less, rest),
			[Tok::Delim('>'), rest @ ..] => (Self::More, rest),
			[Tok::Delim('='), rest @ ..] => (Self::Equal, rest),
			_ => return None,
		})
	}

	/// 左右を入れ替えた比べ方を返す。
	fn flipped(self) -> Self {
		match self {
			Self::Less => Self::More,
			Self::AtMost => Self::AtLeast,
			Self::Equal => Self::Equal,
			Self::AtLeast => Self::AtMost,
			Self::More => Self::Less,
		}
	}

	/// 上限の向きかを返す。`=` は `None`。
	fn is_upper(self) -> Option<bool> {
		match self {
			Self::Less | Self::AtMost => Some(true),
			Self::Equal => None,
			Self::AtLeast | Self::More => Some(false),
		}
	}

	/// 画面の大きさが条件を満たすかを返す。
	fn matches(self, size: f32, value: f32) -> bool {
		match self {
			Self::Less => size < value,
			Self::AtMost => size <= value,
			Self::Equal => size == value,
			Self::AtLeast => size >= value,
			Self::More => size > value,
		}
	}
}

/// `(platform: ...)` で指定できる実行先。
#[derive(Debug, Clone, Copy, PartialEq)]
enum PlatformQuery {
	Ios,
	Android,
	Macos,
	Windows,
	Linux,
	Web,
	Headless,
	Mobile,
	Desktop,
}

impl PlatformQuery {
	/// 条件の値を読む。知らない名前は `None`。
	fn parse(word: &str) -> Option<Self> {
		Some(match &*word.to_ascii_lowercase() {
			"ios" => Self::Ios,
			"android" => Self::Android,
			"macos" => Self::Macos,
			"windows" => Self::Windows,
			"linux" => Self::Linux,
			"web" => Self::Web,
			"headless" => Self::Headless,
			"mobile" => Self::Mobile,
			"desktop" => Self::Desktop,
			_ => return None,
		})
	}

	/// ホストの名前がこの指定に当たるかを返す。
	fn matches(self, host: &str) -> bool {
		match self {
			Self::Ios => host == "ios",
			Self::Android => host == "android",
			Self::Macos => host == "macos",
			Self::Windows => host == "windows",
			Self::Linux => host == "linux",
			Self::Web => host == "web",
			Self::Headless => host == "headless",
			Self::Mobile => matches!(host, "ios" | "android"),
			Self::Desktop => matches!(host, "macos" | "windows" | "linux"),
		}
	}
}

impl Media {
	/// 条件を読む。読めない条件は `Unknown` として残す。
	pub fn parse(tokens: &[Tok]) -> Self {
		let queries = tokens.split(|token| *token == Tok::Comma);

		Self(queries.map(Condition::query).collect())
	}

	/// 読めなかった条件を含むかを返す。
	pub fn has_unknown(&self) -> bool {
		self.0
			.iter()
			.any(|query| query.any(&|condition| *condition == Condition::Unknown))
	}

	/// 読めなかった条件のために、画面がどう変わっても成り立たないかを返す。
	pub fn is_unknown(&self) -> bool {
		self.0.iter().all(Condition::is_unknown)
	}

	/// 幅と高さだけの条件かを返す。
	pub fn is_size_only(&self) -> bool {
		!self.has_unknown()
			&& !self.has_feature(|feature| {
				!matches!(
					feature,
					Feature::Width(..) | Feature::Height(..) | Feature::Landscape(_)
				)
			})
	}

	/// 高さがわからないと決まらない条件があるかを返す。
	pub fn needs_height(&self) -> bool {
		self.has_feature(|feature| !matches!(feature, Feature::Width(..)))
	}

	/// `found` に当たる条件が1つでもあるかを返す。
	fn has_feature(&self, found: fn(&Feature) -> bool) -> bool {
		self.0.iter().any(|query| {
			query.any(
				&|condition| matches!(condition, Condition::Feature(feature) if found(feature)),
			)
		})
	}

	/// 現在の画面とホストの名前で成り立つかを返す。
	pub fn matches(&self, viewport: &Viewport, host: &str) -> bool {
		self.0
			.iter()
			.any(|query| query.evaluate(viewport, host) == Some(true))
	}
}

impl Condition {
	/// `screen and (min-width: 600px)` のような、コンマの間の1つを読む。
	fn query(tokens: &[Tok]) -> Self {
		let (negated, rest) = match tokens {
			[word, rest @ ..] if word.is("not") => (true, rest),
			[word, rest @ ..] if word.is("only") => (false, rest),
			_ => (false, tokens),
		};
		let Some((Tok::Ident(kind), rest)) = rest.split_first() else {
			// 種類がなければ、全体が括弧の条件。
			return Self::parse(tokens);
		};
		let kind = match &*kind.to_ascii_lowercase() {
			"screen" | "all" => Feature::Always,
			"print" | "speech" => Feature::Never,
			_ => return Self::Unknown,
		};
		let mut parts = vec![Self::Feature(kind)];

		match rest {
			[] => {}
			[word, rest @ ..] if word.is("and") => parts.push(Self::parse(rest)),
			_ => return Self::Unknown,
		}

		match negated {
			true => Self::Not(Box::new(Self::All(parts))),
			false => Self::All(parts),
		}
	}

	/// `not A`、`A and B`、`A or B` を読む。`and` と `or` は混ぜられない。
	fn parse(tokens: &[Tok]) -> Self {
		if let [word, condition] = tokens
			&& word.is("not")
		{
			return Self::Not(Box::new(Self::group(condition)));
		}

		let Some((first, rest)) = tokens.split_first() else {
			return Self::Unknown;
		};
		let mut parts = vec![Self::group(first)];
		let is_any = rest.first().is_some_and(|word| word.is("or"));
		let joiner = if is_any { "or" } else { "and" };

		for pair in rest.chunks(2) {
			match pair {
				[word, condition] if word.is(joiner) => parts.push(Self::group(condition)),
				_ => return Self::Unknown,
			}
		}

		match (parts.len(), is_any) {
			(1, _) => parts.remove(0),
			(_, true) => Self::Any(parts),
			(_, false) => Self::All(parts),
		}
	}

	/// 括弧で囲んだ条件を読む。
	fn group(token: &Tok) -> Self {
		let Tok::Func(name, args) = token else {
			return Self::Unknown;
		};

		match (name.is_empty(), args.first()) {
			(true, Some(Tok::Func(inner, _))) if inner.is_empty() => Self::parse(args),
			(true, Some(word)) if word.is("not") => Self::parse(args),
			(true, Some(_)) => Self::range(args)
				.or_else(|| Feature::parse(args).map(Self::Feature))
				.unwrap_or(Self::Unknown),
			_ => Self::Unknown,
		}
	}

	/// `width >= 600px`、`600px <= width`、`400px < width < 600px` を読む。
	fn range(tokens: &[Tok]) -> Option<Self> {
		let (left, rest) = tokens.split_first()?;
		let (first, rest) = Compare::parse(rest)?;
		let (middle, rest) = rest.split_first()?;

		if rest.is_empty() {
			return Feature::size(left, first, middle)
				.or_else(|| Feature::size(middle, first.flipped(), left))
				.map(Self::Feature);
		}

		let (second, rest) = Compare::parse(rest)?;
		let [right] = rest else {
			return None;
		};

		// 2つの記号は同じ向きでなければならない。
		if first.is_upper()? != second.is_upper()? {
			return None;
		}

		Some(Self::All(vec![
			Self::Feature(Feature::size(middle, first.flipped(), left)?),
			Self::Feature(Feature::size(middle, second, right)?),
		]))
	}

	/// 自分か、含まれる条件のどれかが `found` に当たるかを返す。
	fn any(&self, found: &dyn Fn(&Self) -> bool) -> bool {
		found(self)
			|| match self {
				Self::Unknown | Self::Feature(_) => false,
				Self::Not(inner) => inner.any(found),
				Self::All(list) | Self::Any(list) => list.iter().any(|inner| inner.any(found)),
			}
	}

	/// 読めなかった条件のために、決して成り立たないかを返す。
	fn is_unknown(&self) -> bool {
		match self {
			Self::Unknown => true,
			Self::Feature(_) => false,
			Self::Not(inner) => inner.is_unknown(),
			Self::All(list) => list.iter().any(Self::is_unknown),
			Self::Any(list) => list.iter().all(Self::is_unknown),
		}
	}

	/// 成り立つかを返す。読めない条件のために決まらなければ `None`。
	fn evaluate(&self, viewport: &Viewport, host: &str) -> Option<bool> {
		// `decisive` が1つでもあれば決まり、なければ、決まらないものが残るかを見る。
		let combine = |list: &[Self], decisive: bool| {
			let mut result = Some(!decisive);

			for condition in list {
				match condition.evaluate(viewport, host) {
					Some(value) if value == decisive => return Some(decisive),
					Some(_) => {}
					None => result = None,
				}
			}

			result
		};

		match self {
			Self::Unknown => None,
			Self::Feature(feature) => Some(feature.matches(viewport, host)),
			Self::Not(inner) => inner.evaluate(viewport, host).map(|value| !value),
			Self::All(list) => combine(list, false),
			Self::Any(list) => combine(list, true),
		}
	}
}
impl Feature {
	/// `名前: 値` を読む。`:` は字句にする前に空白へ置き換えてある。
	fn parse(tokens: &[Tok]) -> Option<Self> {
		let (name, rest) = tokens.split_first()?;
		let word = |yes: &str, no: &str| match rest {
			[token] if token.is(yes) => Some(true),
			[token] if token.is(no) => Some(false),
			_ => None,
		};

		Some(match &*name.ident()?.to_ascii_lowercase() {
			"width" | "height" => Self::size(name, Compare::Equal, single(rest)?)?,
			"min-width" => Self::Width(Compare::AtLeast, pixels(single(rest)?)?),
			"max-width" => Self::Width(Compare::AtMost, pixels(single(rest)?)?),
			"min-height" => Self::Height(Compare::AtLeast, pixels(single(rest)?)?),
			"max-height" => Self::Height(Compare::AtMost, pixels(single(rest)?)?),
			"platform" => Self::Platform(PlatformQuery::parse(single(rest)?.ident()?)?),
			"orientation" => Self::Landscape(word("landscape", "portrait")?),
			"prefers-color-scheme" => Self::Dark(word("dark", "light")?),
			"prefers-reduced-motion" => {
				Self::ReducedMotion(rest.is_empty() || word("reduce", "no-preference")?)
			}
			"prefers-contrast" => match rest {
				// OSの設定は上げるか標準かだけなので、下げる条件は成り立たない。
				[token] if token.is("less") || token.is("custom") => Self::Never,
				_ => Self::HighContrast(rest.is_empty() || word("more", "no-preference")?),
			},
			_ => return None,
		})
	}

	/// 幅か高さを `value` と比べる条件を作る。
	fn size(name: &Tok, compare: Compare, value: &Tok) -> Option<Self> {
		match name {
			name if name.is("width") => Some(Self::Width(compare, pixels(value)?)),
			name if name.is("height") => Some(Self::Height(compare, pixels(value)?)),
			_ => None,
		}
	}

	/// 現在の画面とホストの名前で成り立つかを返す。
	fn matches(&self, viewport: &Viewport, host: &str) -> bool {
		match *self {
			Self::Always => true,
			Self::Never => false,
			Self::Platform(query) => query.matches(host),
			Self::Width(compare, value) => compare.matches(viewport.width, value),
			Self::Height(compare, value) => compare.matches(viewport.height, value),
			Self::Landscape(expected) => viewport.is_landscape() == expected,
			Self::Dark(expected) => (viewport.color_scheme == ColorScheme::Dark) == expected,
			Self::ReducedMotion(expected) => viewport.reduced_motion == expected,
			Self::HighContrast(expected) => viewport.high_contrast == expected,
		}
	}
}

/// 条件の中の長さを読む。em と rem は、CSSの仕様どおり初期の文字の大きさを使う。
fn pixels(value: &Tok) -> Option<f32> {
	let viewport = Viewport::new(0.0, 0.0, 1.0);
	let units = Units {
		font_size: 16.0,
		root_font_size: 16.0,
		viewport: &viewport,
	};

	units.pixels(value)
}
