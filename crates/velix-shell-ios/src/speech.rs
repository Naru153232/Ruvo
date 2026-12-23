//! 要素の状態を、VoiceOver が読む文に直す。
//!
//! 主な機能
//! - オンとオフ、開閉、割合を表す値
//! - 名前の後に読む補足
//! - 内容が変わったときに知らせる文

use velix_platform::{Checked, Live, Role, SemanticsNode, ValueRange};

/// 名前の次に読む値を返す。伝える状態がなければ `None`。
pub fn value(node: &SemanticsNode) -> Option<String> {
	let state = &node.state;
	let checked = state.checked.filter(|_| !is_choice(node.role));
	let mut parts = Vec::new();

	if let Some(checked) = checked {
		parts.push(match checked {
			Checked::True => "オン".to_owned(),
			Checked::False => "オフ".to_owned(),
			Checked::Mixed => "一部オン".to_owned(),
		});
	}

	if let Some(value) = &node.value {
		parts.push(value.clone());
	} else if let Some(value) = state.range.and_then(percent) {
		parts.push(value);
	}

	if let Some(expanded) = state.expanded {
		let text = if expanded {
			"展開済み"
		} else {
			"折りたたみ済み"
		};

		parts.push(text.to_owned());
	}

	(!parts.is_empty()).then(|| parts.join("、"))
}

/// 値の後に読む補足を返す。
pub fn hint(node: &SemanticsNode) -> Option<String> {
	let mut parts = Vec::new();

	if let Some(description) = &node.state.description {
		parts.push(description.as_str());
	}

	if node.role == Role::TextInput && !node.disabled {
		parts.push("ダブルタップで編集");
	}

	(!parts.is_empty()).then(|| parts.join("、"))
}

/// 「選択中」と読む要素かを返す。
pub fn is_selected(node: &SemanticsNode) -> bool {
	let chosen = is_choice(node.role) && node.state.checked == Some(Checked::True);

	chosen || node.state.selected == Some(true)
}

/// 変化を知らせる文を返す。`before` は同じ要素の前の内容で、現れたばかりなら `None`。
pub fn announcement(before: Option<&SemanticsNode>, node: &SemanticsNode) -> Option<String> {
	if node.state.live == Live::Off {
		return None;
	}

	let text = |node: &SemanticsNode| {
		let label = Some(node.label.clone()).filter(|label| !label.is_empty());
		let parts: Vec<_> = label.into_iter().chain(value(node)).collect();

		parts.join("、")
	};
	let now = text(node);

	(!now.is_empty() && before.map(text).as_ref() != Some(&now)).then_some(now)
}

/// いくつかの中から1つを選ぶ部品かを返す。
fn is_choice(role: Role) -> bool {
	matches!(role, Role::Radio | Role::Tab)
}

/// 範囲の中の位置を百分率で返す。値が分からなければ `None`。
fn percent(range: ValueRange) -> Option<String> {
	let now = range.now?;
	let width = range.max - range.min;

	if width <= 0.0 {
		return None;
	}

	Some(format!("{}%", ((now - range.min) / width * 100.0).round()))
}

#[cfg(test)]
mod tests {
	use super::*;
	use velix_platform::{Rect, SemanticsState};

	/// 状態だけを変えた要素を作る。
	fn node(role: Role, state: SemanticsState) -> SemanticsNode {
		SemanticsNode {
			id: 1,
			role,
			label: "名前".into(),
			value: None,
			bounds: Rect::default(),
			focused: false,
			disabled: false,
			pressable: true,
			state,
		}
	}

	/// チェックは値で、択一の部品は「選択中」で伝え、二重に読まない。
	#[test]
	fn separates_checked_and_selected() {
		let state = |checked| SemanticsState {
			checked: Some(checked),
			..Default::default()
		};
		let checkbox = node(Role::Checkbox, state(Checked::Mixed));
		let radio = node(Role::Radio, state(Checked::True));

		assert_eq!(value(&checkbox).as_deref(), Some("一部オン"));
		assert!(!is_selected(&checkbox));
		assert_eq!(value(&radio), None);
		assert!(is_selected(&radio));
		assert!(!is_selected(&node(Role::Radio, state(Checked::False))));
	}

	/// 割合は範囲の下限から数え、文の指定があればそれを優先する。
	#[test]
	fn describes_ranges() {
		let range = |min, max, now| SemanticsState {
			range: Some(ValueRange { min, max, now }),
			..Default::default()
		};
		let mut slider = node(Role::Slider, range(10.0, 20.0, Some(15.0)));

		assert_eq!(value(&slider).as_deref(), Some("50%"));
		slider.value = Some("中くらい".into());
		assert_eq!(value(&slider).as_deref(), Some("中くらい"));
		assert_eq!(value(&node(Role::ProgressBar, range(0.0, 1.0, None))), None);
		assert_eq!(value(&node(Role::Slider, range(1.0, 1.0, Some(1.0)))), None);
	}

	/// 開閉と補足を、値と使い方の案内に加える。
	#[test]
	fn adds_expansion_and_description() {
		let state = SemanticsState {
			expanded: Some(false),
			description: Some("半角で入力".into()),
			..Default::default()
		};
		let mut input = node(Role::TextInput, state);

		assert_eq!(value(&input).as_deref(), Some("折りたたみ済み"));
		assert_eq!(
			hint(&input).as_deref(),
			Some("半角で入力、ダブルタップで編集")
		);
		input.disabled = true;
		assert_eq!(hint(&input).as_deref(), Some("半角で入力"));
		assert_eq!(hint(&node(Role::Text, Default::default())), None);
	}

	/// 知らせる指定のある要素だけを、内容が変わったときに一度読む。
	#[test]
	fn announces_only_live_changes() {
		let live = SemanticsState {
			live: Live::Polite,
			..Default::default()
		};
		let before = node(Role::Text, live.clone());
		let mut after = before.clone();

		after.bounds.y = 10.0;
		assert_eq!(announcement(Some(&before), &after), None);
		after.label = "保存しました".into();
		assert_eq!(
			announcement(Some(&before), &after).as_deref(),
			Some("保存しました")
		);
		assert_eq!(announcement(None, &after).as_deref(), Some("保存しました"));
		after.state.live = Live::Off;
		assert_eq!(announcement(Some(&before), &after), None);
	}
}
