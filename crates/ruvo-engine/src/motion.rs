//! `transition` と `animation`。時刻から、いま見せるスタイルを作る。

mod events;
mod matrix;
pub(crate) mod property;
mod tracks;

use std::rc::Rc;

use ruvo_platform::Time;

pub(crate) use events::{Changes, MotionEvents};
pub use matrix::mix_matrix;
pub use property::{PROPERTIES, covers};
use property::{Value, mix};
pub(crate) use tracks::Tracks;

use crate::css::style::{AnimationSpec, Easing, Jump, Style, Timing, TransformOp};
use crate::css::value::Length;

/// 動きのない要素や文字列には、2つの一覧の領域を持たせない。
#[derive(Default)]
pub struct NodeMotion {
	active: Option<Box<Active>>,
}

/// 一時停止や `forwards` のため、進めていない動きも値を使う間は残す。
#[derive(Default)]
struct Active {
	transitions: Vec<Running>,
	animations: Vec<Playing>,
}

/// 進行中の遷移。
struct Running {
	/// [`PROPERTIES`] の中の番号。
	property: usize,
	from: Value,
	to: Value,
	start: Time,
	timing: Timing,
	/// 逆向きにしたときに戻る値。逆向きにした遷移では、元の遷移の行き先になる。
	origin: Value,
	/// 逆向きにして縮めた長さの割合。縮めていなければ1。
	shortening: f32,
}

/// 再生中のアニメーション。
struct Playing {
	spec: AnimationSpec,
	/// 始めた時刻。止めていた間の分だけ後ろへずらす。
	start: Time,
	/// 止めている間は、止めた時刻。
	held: Option<Time>,
	/// 最終位置を保つ間も、終了を知らせるのは一度だけ。
	finished: bool,
	tracks: Tracks,
}

/// 進み具合。
enum Progress {
	Before,
	Active(f32),
	After,
}

impl NodeMotion {
	/// 並べ替えは元へ戻る動きではないため、遷移の反転で時間を短くしない。
	pub(crate) fn settle_y(
		&mut self,
		base: &Style,
		shown: &Style,
		offset: f32,
		now: Time,
		changes: &mut Changes,
	) -> bool {
		let mut specs = base.motion.transitions.iter().rev();
		let Some(spec) = specs.find(|spec| covers(&spec.property, "transform")) else {
			return false;
		};

		if !offset.is_finite() || spec.timing.duration + spec.timing.delay <= 0.0 {
			return false;
		}

		let index = PROPERTIES
			.iter()
			.position(|p| p.name == "transform")
			.expect("変形");
		let transitions = &mut self.active.get_or_insert_default().transitions;

		if let Some(at) = transitions.iter().position(|item| item.property == index) {
			changes.transition(&transitions.swap_remove(at), Some(now));
		}

		let mut ops = shown.paint.transform.clone();

		// X、奥行き、回転などはアプリの指定をそのまま引き継ぎ、縦の差だけを外側に足す。
		if let [TransformOp::Translate(x, y, z)] = ops.as_mut_slice() {
			y.px += offset;
			if *x == Length::ZERO && *y == Length::ZERO && *z == 0.0 {
				ops.clear();
			}
		} else if offset != 0.0 {
			ops.insert(
				0,
				TransformOp::Translate(Length::ZERO, Length::px(offset), 0.0),
			);
		}

		if ops != base.paint.transform {
			let from = Value::Transform(ops);

			transitions.push(Running {
				property: index,
				origin: from.clone(),
				from,
				to: (PROPERTIES[index].get)(base),
				start: now,
				timing: spec.timing.clone(),
				shortening: 1.0,
			});
		}
		true
	}

	/// 動いているものがあるかを返す。
	pub fn is_active(&self) -> bool {
		self.active
			.as_ref()
			.is_some_and(|active| !active.transitions.is_empty() || !active.animations.is_empty())
	}

	/// 非表示になった要素の動きを、停止中のものも含めて取り消す。
	pub(crate) fn cancel(&mut self, now: Time, changes: &mut Changes) {
		if let Some(active) = self.active.take() {
			for running in &active.transitions {
				changes.transition(running, Some(now));
			}

			for playing in &active.animations {
				changes.animation(playing, Some(now));
			}
		}
	}

	/// スタイルが `old` から `new` に変わったときに、必要な遷移を始める。
	/// `shown` は直前まで見せていたスタイル。
	pub fn start_transitions(
		&mut self,
		old: &Style,
		new: &Style,
		shown: &Style,
		now: Time,
		changes: &mut Changes,
	) {
		if new.motion.transitions.is_empty()
			&& self
				.active
				.as_ref()
				.is_none_or(|active| active.transitions.is_empty())
		{
			return;
		}

		// 値自体が変わらなくても、transition-property から外れれば遷移はそこで終わる。
		if let Some(active) = &mut self.active {
			active.transitions.retain(|running| {
				let name = PROPERTIES[running.property].name;
				let keep = new.motion.transitions.iter().any(|spec| covers(&spec.property, name));

				if !keep {
					changes.transition(running, Some(now));
				}

				keep
			});
		}

		for (index, property) in PROPERTIES.iter().enumerate() {
			let to = (property.get)(new);

			if (property.get)(old) == to {
				continue;
			}

			let running = self.active.as_mut().and_then(|active| {
				let transitions = &mut active.transitions;
				let at = transitions.iter().position(|r| r.property == index)?;

				Some(transitions.swap_remove(at))
			});

			if let Some(previous) = &running {
				changes.transition(previous, Some(now));
			}

			// 後に書いたものを優先する。
			let mut specs = new.motion.transitions.iter().rev();
			let Some(spec) = specs.find(|spec| covers(&spec.property, property.name)) else {
				continue;
			};
			let from = (property.get)(shown);
			let mut timing = spec.timing.clone();

			if from == to || timing.duration + timing.delay <= 0.0 || mix(&from, &to, 0.5).is_none()
			{
				continue;
			}

			let mut origin = from.clone();
			let mut shortening = 1.0;

			// 途中で元に戻すときは、進んだ分だけの時間で戻す。何度戻しても、
			// 端から端までの長さに対する、進んだ割合で数える。
			if let Some(running) = running.filter(|running| running.origin == to) {
				let progress = running.progress(now) * running.shortening;

				shortening = (progress + 1.0 - running.shortening).abs().clamp(0.0, 1.0);
				timing.duration *= shortening;
				// 負の `transition-delay` は、同じ割合で縮める。
				timing.delay = timing.delay.max(timing.delay * shortening);
				origin = running.to;
			}

			// 指定だけでは確保せず、実際に変化した値から持つ。
			let transitions = &mut self.active.get_or_insert_default().transitions;

			if transitions.is_empty() {
				transitions.reserve_exact(1);
			}

			transitions.push(Running {
				property: index,
				from,
				to,
				start: now,
				timing,
				origin,
				shortening,
			});
		}
	}

	/// 再生するアニメーションを入れ替える。同じ名前のものは途中から続ける。
	pub fn set_animations(
		&mut self,
		specs: &[AnimationSpec],
		now: Time,
		changes: &mut Changes,
		mut tracks: impl FnMut(&str) -> Option<Tracks>,
	) {
		let mut old = self
			.active
			.as_mut()
			.map(|active| std::mem::take(&mut active.animations))
			.unwrap_or_default();

		// 同名のアニメーションが複数あれば、末尾の指定から一対一で引き継ぐ。
		for spec in specs.iter().rev() {
			if let Some(tracks) = tracks(&spec.name) {
				let previous = old.iter().rposition(|playing| playing.spec.name == spec.name);
				let (mut start, held, finished) = match previous {
					Some(at) => {
						let playing = old.remove(at);

						(playing.start, playing.held, playing.finished)
					}
					None => (now, None, false),
				};

				if let Some(held) = held.filter(|_| !spec.paused) {
					start += now - held;
				}

				let animations = &mut self.active.get_or_insert_default().animations;

				if animations.is_empty() {
					animations.reserve_exact(1);
				}

				animations.push(Playing {
					spec: spec.clone(),
					start,
					held: spec.paused.then(|| held.unwrap_or(now)),
					finished,
					tracks,
				});
			}
		}

		if let Some(active) = &mut self.active {
			active.animations.reverse();
		}

		for removed in &old {
			changes.animation(removed, Some(now));
		}
	}

	/// いま見せるスタイルを返す。終わった遷移は取り除く。2つ目の値は、続きがあるか。
	pub fn sample(
		&mut self,
		base: &Rc<Style>,
		now: Time,
		changes: &mut Changes,
	) -> (Rc<Style>, bool) {
		let Some(active) = self.active.as_mut() else {
			return (base.clone(), false);
		};

		active.transitions.retain(|running| {
			let timing = &running.timing;
			let keep = now < running.start + f64::from(timing.delay + timing.duration);

			if !keep {
				changes.transition(running, None);
			}

			keep
		});

		if active.transitions.is_empty() && active.animations.is_empty() {
			self.active = None;
			return (base.clone(), false);
		}

		let mut style = (**base).clone();
		let mut running = !active.transitions.is_empty();

		for playing in &mut active.animations {
			running |= playing.apply(&mut style, base, now, changes);
		}

		for transition in &active.transitions {
			let value = mix(&transition.from, &transition.to, transition.progress(now));

			if let Some(value) = value {
				(PROPERTIES[transition.property].set)(&mut style, value);
			}
		}

		(Rc::new(style), running)
	}
}

impl Running {
	/// 0から1の進み具合を返す。始まる前は0。
	fn progress(&self, now: Time) -> f32 {
		let elapsed = (now - self.start) as f32 - self.timing.delay;
		let linear = (elapsed / self.timing.duration.max(0.001)).clamp(0.0, 1.0);

		ease(self.timing.easing.clone(), linear)
	}
}

impl Playing {
	/// いまの値を `style` に入れ、まだ続くかを返す。
	fn apply(&mut self, style: &mut Style, base: &Style, now: Time, changes: &mut Changes) -> bool {
		let phase = self.progress(now);
		let ended = matches!(phase, Progress::After);

		if ended && self.spec.iterations.is_finite() {
			changes.animation(self, None);
		}

		self.finished = ended;
		let (progress, continues) = match phase {
			Progress::Before if self.spec.fill_backwards => (self.directed(0.0), !self.spec.paused),
			Progress::Before => return !self.spec.paused,
			Progress::Active(progress) => (progress, !self.spec.paused),
			Progress::After if self.spec.fill_forwards => {
				(self.directed(self.spec.iterations.max(0.0)), false)
			}
			Progress::After => return false,
		};

		self.tracks
			.apply(style, base, progress, &self.spec.timing.easing);
		continues
	}

	/// 時刻から進み具合を求める。
	fn progress(&self, now: Time) -> Progress {
		let elapsed = (self.held.unwrap_or(now) - self.start) as f32 - self.spec.timing.delay;
		let duration = self.spec.timing.duration;

		if elapsed < 0.0 {
			return Progress::Before;
		}

		if duration <= 0.0 || elapsed >= duration * self.spec.iterations {
			return Progress::After;
		}

		Progress::Active(self.directed(elapsed / duration))
	}

	/// 繰り返した回数を含む進み具合を、向きを考えた0から1の位置にする。
	fn directed(&self, total: f32) -> f32 {
		if !total.is_finite() {
			return 1.0;
		}

		let mut turn = total.floor();
		let mut position = total - turn;

		// ちょうど終わりなら、最後の回の終わりとみなす。
		if position == 0.0 && total > 0.0 && total >= self.spec.iterations {
			turn -= 1.0;
			position = 1.0;
		}

		let flipped = self.spec.alternate && turn % 2.0 == 1.0;

		if flipped != self.spec.reverse {
			1.0 - position
		} else {
			position
		}
	}
}

/// 進み方の曲線を当てる。
pub fn ease(easing: Easing, t: f32) -> f32 {
	match easing {
		Easing::Linear => t,
		Easing::Points(points) => {
			// `t` 以下の最後の点から次の点へ引いた直線を使う。端の外は端の直線を延ばす。
			let after = points.partition_point(|(input, _)| *input <= t);
			let end = after.clamp(1, points.len() - 1);
			let [(x1, y1), (x2, y2)] = [points[end - 1], points[end]];

			if x2 > x1 {
				y1 + (y2 - y1) * (t - x1) / (x2 - x1)
			} else if t < x1 {
				y1
			} else {
				y2
			}
		}
		Easing::Steps(steps, jump) => {
			let steps = steps.max(1) as f32;
			// 始まりですぐ跳ぶ数と、全体で跳ぶ回数。
			let (first, jumps) = match jump {
				Jump::Start => (1.0, steps),
				Jump::End => (0.0, steps),
				Jump::None => (0.0, (steps - 1.0).max(1.0)),
				Jump::Both => (1.0, steps + 1.0),
			};

			(((t * steps).floor() + first) / jumps).min(1.0)
		}
		Easing::Bezier(x1, y1, x2, y2) => {
			if t <= 0.0 || t >= 1.0 {
				return t.clamp(0.0, 1.0);
			}

			let curve = |a: f32, b: f32, s: f32| {
				let r = 1.0 - s;

				3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
			};
			// xは単調に増えるので、二分探索で求める。
			let (mut low, mut high) = (0.0, 1.0);

			for _ in 0..20 {
				let middle = (low + high) / 2.0;

				match curve(x1, x2, middle) < t {
					true => low = middle,
					false => high = middle,
				}
			}

			curve(y1, y2, (low + high) / 2.0)
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::css::style::Transition;

	/// 透明度の遷移が時間どおりに進み、逆戻りは進んだ分だけで終わることを確認する。
	#[test]
	fn transitions_run_and_reverse() {
		let with_opacity = |opacity: f32| {
			let mut style = Style::default();

			style.paint.opacity = opacity;
			style.motion.transitions = vec![Transition {
				property: "opacity".into(),
				timing: Timing {
					duration: 100.0,
					delay: 0.0,
					easing: Easing::Linear,
				},
			}];
			Rc::new(style)
		};
		let (zero, one) = (with_opacity(0.0), with_opacity(1.0));
		let mut motion = NodeMotion::default();
		let mut changes = Changes::default();

		motion.start_transitions(&zero, &zero, &zero, 0.0, &mut changes);
		assert!(motion.active.is_none());
		motion.start_transitions(&zero, &one, &zero, 0.0, &mut changes);
		assert!(motion.is_active());
		let (shown, running) = motion.sample(&one, 25.0, &mut changes);

		assert_eq!((shown.paint.opacity, running), (0.25, true));
		motion.start_transitions(&one, &zero, &shown, 25.0, &mut changes);
		assert_eq!(motion.sample(&zero, 37.5, &mut changes).0.paint.opacity, 0.125);
		let (shown, running) = motion.sample(&zero, 50.0, &mut changes);

		assert_eq!((shown.paint.opacity, running), (0.0, false));
		assert!(motion.active.is_none());
	}

	/// `ease-in-out` の中央が半分になることと、段階的な進み方を確認する。
	#[test]
	fn easing_curves() {
		let middle = ease(Easing::Bezier(0.42, 0.0, 0.58, 1.0), 0.5);

		assert!((middle - 0.5).abs() < 0.001);
		assert_eq!(ease(Easing::Steps(4, Jump::End), 0.6), 0.5);
		assert_eq!(ease(Easing::Steps(4, Jump::Start), 0.6), 0.75);
		assert_eq!(ease(Easing::Steps(3, Jump::None), 0.4), 0.5);
		assert_eq!(ease(Easing::Steps(3, Jump::None), 0.9), 1.0);
		assert_eq!(ease(Easing::Steps(3, Jump::Both), 0.0), 0.25);
		assert_eq!(ease(Easing::Steps(3, Jump::Both), 1.0), 1.0);
	}
}
