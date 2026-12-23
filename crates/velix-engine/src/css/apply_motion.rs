//! `transition` と `animation` のプロパティ。

use super::apply::Applied;
use super::style::{AnimationSpec, Easing, Style, Timing, Transition};
use super::token::Tok;
use super::value::time;

const EASE: Easing = Easing::Bezier(0.25, 0.1, 0.25, 1.0);

/// このファイルが扱うプロパティなら反映する。
pub fn apply(style: &mut Style, name: &str, value: &[Tok]) -> Option<Applied> {
	let done = match name {
		"transition" => list(value, transition).map(|value| style.motion.transitions = value),
		"animation" => list(value, animation).map(|value| style.motion.animations = value),
		_ => return None,
	};

	Some(done.into())
}

/// コンマ区切りの一覧を読む。`none` は空になる。
fn list<T>(value: &[Tok], read: fn(&[Tok]) -> Option<T>) -> Option<Vec<T>> {
	if matches!(value, [token] if token.is("none")) {
		return Some(Vec::new());
	}

	value
		.split(|token| *token == Tok::Comma)
		.map(read)
		.collect()
}

/// 時間と進み方を集める。1つ目の時間が長さ、2つ目が遅れになる。
#[derive(Default)]
struct TimingParts {
	duration: Option<f32>,
	delay: Option<f32>,
	easing: Option<Easing>,
}

impl TimingParts {
	/// 時間か進み方なら取り込んで `true` を返す。
	fn take(&mut self, token: &Tok) -> bool {
		if let Some(value) = time(token) {
			let slot = match self.duration {
				None => &mut self.duration,
				Some(_) => &mut self.delay,
			};

			*slot = Some(value);
			return true;
		}

		let easing = easing(token);

		if easing.is_some() {
			self.easing = easing;
		}

		easing.is_some()
	}

	/// 省略された値を補う。
	fn finish(self) -> Timing {
		Timing {
			duration: self.duration.unwrap_or(0.0).max(0.0),
			delay: self.delay.unwrap_or(0.0),
			easing: self.easing.unwrap_or(EASE),
		}
	}
}

/// 進み方を読む。
fn easing(token: &Tok) -> Option<Easing> {
	match token {
		Tok::Ident(name) => Some(match &**name {
			"linear" => Easing::Linear,
			"ease" => EASE,
			"ease-in" => Easing::Bezier(0.42, 0.0, 1.0, 1.0),
			"ease-out" => Easing::Bezier(0.0, 0.0, 0.58, 1.0),
			"ease-in-out" => Easing::Bezier(0.42, 0.0, 0.58, 1.0),
			"step-start" => Easing::Steps(1, true),
			"step-end" => Easing::Steps(1, false),
			_ => return None,
		}),
		Tok::Func(name, args) if &**name == "cubic-bezier" => match args[..] {
			[
				Tok::Number(a),
				Tok::Comma,
				Tok::Number(b),
				Tok::Comma,
				Tok::Number(c),
				Tok::Comma,
				Tok::Number(d),
			] if (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&c) => Some(Easing::Bezier(a, b, c, d)),
			_ => None,
		},
		Tok::Func(name, args) if &**name == "steps" => {
			let Some(Tok::Number(count)) = args.first() else {
				return None;
			};
			let start = args
				.get(2)
				.is_some_and(|token| token.is("start") || token.is("jump-start"));

			(*count >= 1.0).then_some(Easing::Steps(*count as u32, start))
		}
		_ => None,
	}
}

/// `transform 150ms ease` を読む。
fn transition(value: &[Tok]) -> Option<Transition> {
	let mut parts = TimingParts::default();
	let mut property = None;

	for token in value {
		if !parts.take(token) {
			property = Some(token.ident()?.into());
		}
	}

	(!value.is_empty()).then(|| Transition {
		property: property.unwrap_or_else(|| "all".into()),
		timing: parts.finish(),
	})
}

/// `spin 1s linear infinite` を読む。
fn animation(value: &[Tok]) -> Option<AnimationSpec> {
	let mut parts = TimingParts::default();
	let mut name = None;
	let mut spec = AnimationSpec {
		name: "".into(),
		timing: TimingParts::default().finish(),
		iterations: 1.0,
		reverse: false,
		alternate: false,
		fill_backwards: false,
		fill_forwards: false,
		paused: false,
	};

	for token in value {
		if parts.take(token) {
			continue;
		}

		match token {
			Tok::Number(count) => spec.iterations = count.max(0.0),
			Tok::Ident(word) => match &**word {
				"infinite" => spec.iterations = f32::INFINITY,
				"normal" | "running" | "none" => {}
				"reverse" => spec.reverse = true,
				"alternate" => spec.alternate = true,
				"alternate-reverse" => (spec.alternate, spec.reverse) = (true, true),
				"forwards" => spec.fill_forwards = true,
				"backwards" => spec.fill_backwards = true,
				"both" => (spec.fill_forwards, spec.fill_backwards) = (true, true),
				"paused" => spec.paused = true,
				_ => name = Some(word.clone()),
			},
			_ => return None,
		}
	}

	spec.name = name?;
	spec.timing = parts.finish();
	Some(spec)
}
