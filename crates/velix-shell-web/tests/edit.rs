//! ブラウザの編集結果から求めた操作を適用すると、同じ状態になることを確かめる。

use std::ops::Range;

use velix_shell_web::edit::{EditState, EditStep, plan_edit};

/// 状態を作る。
fn state(text: &str, selection: Range<usize>, composing: Option<Range<usize>>) -> EditState {
	EditState {
		text: text.to_owned(),
		selection,
		is_backward: false,
		composing,
	}
}

/// Engine の代わりに操作を適用する。
fn apply(state: &mut EditState, steps: Vec<EditStep>) {
	for step in steps {
		let mut units: Vec<u16> = state.text.encode_utf16().collect();

		match step {
			EditStep::FinishComposing => state.composing = None,
			EditStep::Select(range) => state.selection = range,
			EditStep::Replace(range, text) => {
				let end = range.start + text.encode_utf16().count();

				units.splice(range, text.encode_utf16());
				state.selection = end..end;
			}
			EditStep::Compose(text, selection) => {
				let target = state.composing.clone().unwrap_or(state.selection.clone());
				let start = target.start;

				units.splice(target, text.encode_utf16());
				state.composing = Some(start..start + text.encode_utf16().count());
				state.selection = start + selection.start..start + selection.end;
			}
		}

		state.text = String::from_utf16(&units).expect("文字の途中で切れた");
	}
}

/// 日本語の変換を始め、書き換え、確定するまでを追う。
#[test]
fn follows_a_japanese_composition() {
	let mut engine = state("前後", 1..1, None);

	for next in [
		state("前n後", 2..2, Some(1..2)),
		state("前にほん後", 4..4, Some(1..4)),
		state("前日本後", 1..3, Some(1..3)),
		state("前日本後", 3..3, None),
	] {
		let steps = plan_edit(&engine, &next);

		assert!(
			!steps
				.iter()
				.any(|step| matches!(step, EditStep::Replace(..))),
			"変換だけで表せるはず: {steps:?}"
		);
		apply(&mut engine, steps);
		assert_eq!(engine, next);
	}
}

/// 変換の開始が選択範囲の置き換えを兼ねる場合を確かめる。
#[test]
fn composition_replaces_the_selection() {
	let mut engine = state("abcd", 1..3, None);
	let next = state("aかd", 2..2, Some(1..2));
	let steps = plan_edit(&engine, &next);

	apply(&mut engine, steps);
	assert_eq!(engine, next);
}

/// Android のように、入力済みの単語が変換中に戻る場合を確かめる。
#[test]
fn composition_can_reopen_existing_text() {
	let mut engine = state("say hello", 9..9, None);
	let next = state("say hellos", 10..10, Some(4..10));
	let steps = plan_edit(&engine, &next);

	apply(&mut engine, steps);
	assert_eq!(engine, next);
}

/// 挿入、削除、貼り付けでは、変わった部分だけを置き換える。
#[test]
fn replaces_only_what_changed() {
	let steps = plan_edit(
		&state("こんにちは", 5..5, None),
		&state("こんばんは", 4..4, None),
	);

	assert_eq!(
		steps,
		[
			EditStep::Replace(2..4, "ばん".into()),
			EditStep::Select(4..4)
		]
	);
	assert!(plan_edit(&state("a", 0..1, None), &state("a", 0..1, None)).is_empty());
	let steps = plan_edit(&state("a", 0..0, None), &state("a", 0..1, None));

	assert_eq!(steps, [EditStep::Select(0..1)]);
}

/// 左へ広げた選択では、始まりの位置がキャレットになる。
#[test]
fn keeps_the_caret_at_the_start_of_a_backward_selection() {
	let next = EditState {
		is_backward: true,
		..state("abcd", 1..3, None)
	};
	let steps = plan_edit(&state("abcd", 2..3, None), &next);

	assert_eq!(steps.len(), 1);
	assert!(matches!(&steps[0], EditStep::Select(range) if range.start == 3 && range.end == 1));
}

/// 前半か後半が同じ絵文字に変えても、文字の途中で切らない。
#[test]
fn keeps_surrogate_pairs_whole() {
	for (before, after) in [("x😀y", "x😁y"), ("😀", "🐀"), ("😀😀", "😀")] {
		let mut engine = state(before, 0..0, None);
		let next = state(after, 0..0, None);
		let steps = plan_edit(&engine, &next);

		apply(&mut engine, steps);
		assert_eq!(engine, next);
	}
}
