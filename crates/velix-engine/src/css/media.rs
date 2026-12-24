//! `@media` の条件。画面の状態が変わるたびに評価し直す。

use velix_platform::{ColorScheme, Viewport};

use super::token::Tok;
use super::value::Units;

/// どれか1つの一覧を満たせば成り立つ条件。
#[derive(Debug, Clone, PartialEq)]
pub struct Media(Vec<Query>);

#[derive(Debug, Clone, PartialEq)]
struct Query {
	negated: bool,
	/// すべて満たす必要がある。
	features: Vec<Feature>,
}

#[derive(Debug, Clone, PartialEq)]
enum Feature {
	Never,
	MinWidth(f32),
	MaxWidth(f32),
	MinHeight(f32),
	MaxHeight(f32),
	Landscape(bool),
	Dark(bool),
	ReducedMotion(bool),
	HighContrast(bool),
	Platform(PlatformQuery),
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
	/// 条件を読む。知らない条件があれば `None`。
	pub fn parse(tokens: &[Tok]) -> Option<Self> {
		tokens
			.split(|token| *token == Tok::Comma)
			.map(Query::parse)
			.collect::<Option<_>>()
			.map(Self)
	}

	/// 幅と高さだけの条件かを返す。
	pub fn is_size_only(&self) -> bool {
		self.features().all(|feature| {
			matches!(
				feature,
				Feature::MinWidth(_)
					| Feature::MaxWidth(_)
					| Feature::MinHeight(_)
					| Feature::MaxHeight(_)
					| Feature::Landscape(_)
			)
		})
	}

	/// 高さがわからないと決まらない条件があるかを返す。
	pub fn needs_height(&self) -> bool {
		self.features()
			.any(|feature| !matches!(feature, Feature::MinWidth(_) | Feature::MaxWidth(_)))
	}

	/// すべての条件を返す。
	fn features(&self) -> impl Iterator<Item = &Feature> {
		self.0.iter().flat_map(|query| &query.features)
	}

	/// 現在の画面とホストの名前で成り立つかを返す。
	pub fn matches(&self, viewport: &Viewport, host: &str) -> bool {
		self.0.iter().any(|query| {
			query
				.features
				.iter()
				.all(|feature| feature.matches(viewport, host))
				!= query.negated
		})
	}
}

impl Query {
	/// `screen and (min-width: 600px)` を読む。
	fn parse(tokens: &[Tok]) -> Option<Self> {
		let mut query = Self {
			negated: false,
			features: Vec::new(),
		};

		for token in tokens {
			match token {
				Tok::Func(name, args) if name.is_empty() => {
					query.features.extend(Feature::parse(args)?);
				}
				Tok::Ident(word) => match &*word.to_ascii_lowercase() {
					"not" => query.negated = true,
					"print" | "speech" => query.features.push(Feature::Never),
					"and" | "only" | "screen" | "all" => {}
					_ => return None,
				},
				_ => return None,
			}
		}

		(!tokens.is_empty()).then_some(query)
	}
}

impl Feature {
	/// 括弧の中を読む。`:` は字句にする前に空白へ置き換えてある。
	fn parse(tokens: &[Tok]) -> Option<Vec<Self>> {
		if let [low, Tok::Delim('<'), rest @ ..] = tokens
			&& let [name, Tok::Delim('<'), high @ ..] = skip_equal(rest)
		{
			let low = Self::bound(name.ident()?, true, low)?;
			let high = Self::bound(name.ident()?, false, skip_equal(high).first()?)?;

			return Some(vec![low, high]);
		}

		let (name, rest) = tokens.split_first()?;
		let name = name.ident()?.to_ascii_lowercase();
		let word = |yes: &str, no: &str| match rest {
			[token] if token.is(yes) => Some(true),
			[token] if token.is(no) => Some(false),
			_ => None,
		};
		let feature = match rest {
			[Tok::Delim('>'), value @ ..] => Self::bound(&name, true, skip_equal(value).first()?)?,
			[Tok::Delim('<'), value @ ..] => Self::bound(&name, false, skip_equal(value).first()?)?,
			_ => match &*name {
				"platform" => match rest {
					[token] => Self::Platform(PlatformQuery::parse(token.ident()?)?),
					_ => return None,
				},
				"min-width" | "min-height" => Self::bound(&name[4..], true, rest.first()?)?,
				"max-width" | "max-height" => Self::bound(&name[4..], false, rest.first()?)?,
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
			},
		};

		Some(vec![feature])
	}

	/// 幅か高さの下限または上限を作る。
	fn bound(name: &str, is_min: bool, value: &Tok) -> Option<Self> {
		// 条件の中の em と rem は、CSSの仕様どおり初期の文字の大きさを使う。
		let viewport = Viewport::new(0.0, 0.0, 1.0);
		let units = Units {
			font_size: 16.0,
			root_font_size: 16.0,
			viewport: &viewport,
		};
		let value = units.pixels(value)?;

		Some(match (name, is_min) {
			("width", true) => Self::MinWidth(value),
			("width", false) => Self::MaxWidth(value),
			("height", true) => Self::MinHeight(value),
			("height", false) => Self::MaxHeight(value),
			_ => return None,
		})
	}

	/// 現在の画面とホストの名前で成り立つかを返す。
	fn matches(&self, viewport: &Viewport, host: &str) -> bool {
		match *self {
			Self::Never => false,
			Self::Platform(query) => query.matches(host),
			Self::MinWidth(value) => viewport.width >= value,
			Self::MaxWidth(value) => viewport.width <= value,
			Self::MinHeight(value) => viewport.height >= value,
			Self::MaxHeight(value) => viewport.height <= value,
			Self::Landscape(expected) => viewport.is_landscape() == expected,
			Self::Dark(expected) => (viewport.color_scheme == ColorScheme::Dark) == expected,
			Self::ReducedMotion(expected) => viewport.reduced_motion == expected,
			Self::HighContrast(expected) => viewport.high_contrast == expected,
		}
	}
}

/// `>=` の `=` を飛ばす。境界を含むかどうかの差は無視する。
fn skip_equal(tokens: &[Tok]) -> &[Tok] {
	match tokens {
		[Tok::Delim('='), rest @ ..] => rest,
		_ => tokens,
	}
}
