//! 支援技術に渡す役割と状態、支援技術からの操作を、画面なしで確認する。

mod common;

use common::{App, module};
use ruvo_engine::encode_semantics;
use ruvo_platform::{Checked, Live, Role, SemanticsNode, ValueRange};
use serde_json::Value;

/// 根の下に1つの要素を置き、その読み上げ情報を返す。`ops` では番号2の要素に属性を付ける。
fn only(tag: &str, ops: &str) -> SemanticsNode {
	let mut nodes = nodes(tag, ops);

	assert_eq!(nodes.len(), 1, "{tag} {ops}");
	nodes.remove(0)
}

/// 番号2の要素だけを持つ画面の、読み上げの一覧を返す。
fn nodes(tag: &str, ops: &str) -> Vec<SemanticsNode> {
	let ops =
		format!("['create',1,'view'],['create',2,'{tag}'],['insert',1,2,null],{ops}['root',1]");

	App::with_ops(&ops, "").engine.semantics()
}

/// イベントの種類とキーを記録する画面を作る。
fn recording(ops: &str) -> App {
	let mut app = App::new();
	let code = format!(
		"const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],{ops}['root',1]]);
		v.onEvent((id, type, e) => {{
			if (type === 'click') console.log('click ' + id);
			if (type === 'keydown') {{ console.log(e.key + ' ' + id); return e.key.startsWith('Arrow'); }}
		}});"
	);

	app.update(
		vec![module("src/App.tsx", &code)],
		"view{width:100px;height:40px}",
	);
	assert_eq!(app.errors(), Vec::<String>::new());
	app
}

/// `role` 属性で、部品の種類を支援技術に伝えられる。
#[test]
fn role_attribute_names_the_kind_of_control() {
	for (name, role, pressable) in [
		("button", Role::Button, true),
		("link", Role::Link, true),
		("checkbox", Role::Checkbox, true),
		("radio", Role::Radio, true),
		("switch", Role::Switch, true),
		("tab", Role::Tab, true),
		("treeitem", Role::TreeItem, true),
		("slider", Role::Slider, false),
		("progressbar", Role::ProgressBar, false),
		("heading", Role::Heading, false),
		("img", Role::Image, false),
	] {
		let node = only(
			"view",
			&format!(
				"['prop',2,'role','{name}'],['create',3,'text'],['create',4,'text'],['insert',2,3,null],['text',5,'設定'],['insert',3,5,null],"
			),
		);

		assert_eq!((node.role, node.pressable), (role, pressable), "{name}");
		assert_eq!(node.label, "設定", "{name}");
	}
}

/// 知らない役割と入れ物の役割では、中身をこれまでどおり公開する。
#[test]
fn unknown_and_container_roles_keep_their_children() {
	for name in ["list", "未知", "none"] {
		let node = only(
			"view",
			&format!("['prop',2,'role','{name}'],['create',3,'button'],['insert',2,3,null],"),
		);

		assert_eq!((node.id, node.role), (3, Role::Button), "{name}");
	}
}

/// 操作できる標準の部品は、操作できない役割に書き換えられない。
#[test]
fn native_controls_stay_operable() {
	let button = only("button", "['prop',2,'role','heading'],");

	assert_eq!((button.role, button.pressable), (Role::Button, true));
	let input = only("input", "['prop',2,'role','button'],");

	assert_eq!((input.role, input.pressable), (Role::TextInput, false));
	assert_eq!(
		only("button", "['prop',2,'role','checkbox'],").role,
		Role::Checkbox
	);
}

/// チェックは3つの状態を区別し、指定がない選択部品はオフとして扱う。
#[test]
fn checked_state_has_three_values() {
	for (value, expected) in [
		("true", Checked::True),
		("'true'", Checked::True),
		("false", Checked::False),
		("'mixed'", Checked::Mixed),
		("null", Checked::False),
	] {
		let node = only(
			"button",
			&format!("['prop',2,'role','checkbox'],['prop',2,'aria-checked',{value}],"),
		);

		assert_eq!(node.state.checked, Some(expected), "{value}");
	}

	// CSS の :checked と同じ属性でも伝わる。
	let node = only(
		"button",
		"['prop',2,'role','switch'],['prop',2,'checked',true],",
	);

	assert_eq!(node.state.checked, Some(Checked::True));
	// 切り替えボタンだけがオンとオフを持ち、普通のボタンは持たない。
	let node = only("button", "['prop',2,'aria-pressed',true],");

	assert_eq!(node.state.checked, Some(Checked::True));
	assert_eq!(only("button", "").state.checked, None);
}

/// 選択、開閉、見出しの深さ、補足の説明を伝える。
#[test]
fn other_states_are_reported() {
	let tab = only(
		"button",
		"['prop',2,'role','tab'],['prop',2,'aria-selected',true],",
	);

	assert_eq!(tab.state.selected, Some(true));
	assert_eq!(
		only("button", "['prop',2,'role','tab'],").state.selected,
		Some(false)
	);
	let menu = only(
		"button",
		"['prop',2,'aria-expanded',false],['prop',2,'aria-description','並べ替え'],",
	);

	assert_eq!(menu.state.expanded, Some(false));
	assert_eq!(menu.state.description.as_deref(), Some("並べ替え"));
	assert_eq!(only("button", "").state, Default::default());
	assert_eq!(
		only(
			"text",
			"['prop',2,'role','heading'],['prop',2,'aria-level',3],"
		)
		.state
		.level,
		Some(3)
	);
	assert_eq!(
		only("text", "['prop',2,'role','heading'],").state.level,
		Some(2)
	);
	assert_eq!(
		only(
			"text",
			"['prop',2,'role','heading'],['prop',2,'aria-level','0'],"
		)
		.state
		.level,
		Some(2)
	);
	assert!(only("button", "['prop',2,'aria-disabled',true],").disabled);
}

/// 値の範囲を渡し、壊れた範囲と範囲外の値を直す。
#[test]
fn ranges_are_validated() {
	let range = |ops: &str| {
		only("view", &format!("['prop',2,'role','slider'],{ops}"))
			.state
			.range
	};
	let expected = |min, max, now| Some(ValueRange { min, max, now });

	assert_eq!(range(""), expected(0.0, 100.0, None));
	assert_eq!(
		range(
			"['prop',2,'aria-valuemin',-1],['prop',2,'aria-valuemax','1'],['prop',2,'aria-valuenow',0.5],"
		),
		expected(-1.0, 1.0, Some(0.5))
	);
	assert_eq!(
		range("['prop',2,'aria-valuenow',150],"),
		expected(0.0, 100.0, Some(100.0))
	);
	assert_eq!(
		range("['prop',2,'aria-valuemax',-5],['prop',2,'aria-valuenow',1],"),
		None
	);
	assert_eq!(
		range("['prop',2,'aria-valuenow','NaN'],"),
		expected(0.0, 100.0, None)
	);
	let node = only(
		"view",
		"['prop',2,'role','progressbar'],['prop',2,'aria-valuetext','残り3分'],",
	);

	assert_eq!(node.value.as_deref(), Some("残り3分"));
}

/// 自動で読み上げる範囲は、中の要素にも及ぶ。内側の指定が優先する。
#[test]
fn live_regions_cover_their_contents() {
	let live = |ops: &str| {
		let ops = format!("{ops}['create',3,'text'],['insert',2,3,null],");

		only("view", &ops).state.live
	};

	assert_eq!(live(""), Live::Off);
	assert_eq!(live("['prop',2,'role','alert'],"), Live::Assertive);
	assert_eq!(live("['prop',2,'role','status'],"), Live::Polite);
	assert_eq!(live("['prop',2,'aria-live','assertive'],"), Live::Assertive);
	assert_eq!(
		live("['prop',2,'role','alert'],['prop',2,'aria-live','off'],"),
		Live::Off
	);
	assert_eq!(
		live("['prop',2,'aria-live','polite'],['prop',3,'aria-live','off'],"),
		Live::Polite
	);
}

/// 画像だけのボタンと、名前を付けた部分のあるボタンにも読み上げる名前が付く。
#[test]
fn names_include_images_and_labelled_parts() {
	let button = only(
		"button",
		"['create',3,'image'],['prop',3,'alt','検索'],['insert',2,3,null],",
	);

	assert_eq!(button.label, "検索");
	let button = only(
		"button",
		"['create',3,'text'],['prop',3,'aria-label','3件'],['insert',2,3,null],['text',4,'③'],['insert',3,4,null],",
	);

	assert_eq!(button.label, "3件");
}

/// 飾りの指定は画像だけを読み上げから外し、文字と操作は残す。
#[test]
fn presentation_hides_only_images() {
	assert!(
		nodes(
			"image",
			"['prop',2,'role','presentation'],['prop',2,'alt','飾り'],"
		)
		.is_empty()
	);
	let node = |tag| {
		only(
			tag,
			"['prop',2,'role','none'],['text',3,'保存'],['insert',2,3,null],",
		)
	};

	assert_eq!(
		(node("text").role, node("text").label),
		(Role::Text, "保存".into())
	);
	assert_eq!(node("button").role, Role::Button);
	// 操作の名前にも、飾りの画像の文を混ぜない。
	let button = only(
		"button",
		"['create',3,'image'],['prop',3,'alt','飾り'],['prop',3,'role','none'],['insert',2,3,null],
		['text',4,'保存'],['insert',2,4,null],",
	);

	assert_eq!(button.label, "保存");
}

/// 見出しと段落の中のボタンやリンクも一覧に出し、支援技術から押せる。
#[test]
fn controls_inside_headings_and_text_are_exposed() {
	let mut app = recording(
		"['create',2,'view'],['prop',2,'role','heading'],['insert',1,2,null],
		['create',3,'button'],['prop',3,'aria-expanded',false],['insert',2,3,null],
		['text',4,'詳細'],['insert',3,4,null],",
	);
	let found = |app: &App| -> Vec<_> {
		let nodes = app.engine.semantics();

		nodes
			.into_iter()
			.map(|node| (node.id, node.role, node.label))
			.collect()
	};

	assert_eq!(
		found(&app),
		[
			(2, Role::Heading, "詳細".into()),
			(3, Role::Button, "詳細".to_owned())
		]
	);
	assert!(app.engine.accessibility_activate(3));

	let mut app = recording(
		"['create',2,'text'],['insert',1,2,null],['text',3,'規約は'],['insert',2,3,null],
		['create',4,'text'],['prop',4,'role','link'],['insert',2,4,null],['text',5,'こちら'],['insert',4,5,null],",
	);

	assert_eq!(
		found(&app),
		[
			(2, Role::Text, "規約はこちら".into()),
			(4, Role::Link, "こちら".to_owned())
		]
	);
	// 段落の一部には自分の枠がないので、段落の位置を使う。
	let nodes = app.engine.semantics();

	assert!(nodes[0].bounds.width > 0.0);
	assert_eq!(nodes[1].bounds, nodes[0].bounds);
	assert!(app.engine.accessibility_activate(4));
	assert!(app.engine.semantics()[1].focused);
}

/// 押せる役割を付けた要素は、支援技術でもキーボードでもボタンと同じように押せる。
#[test]
fn pressable_roles_work_without_a_pointer() {
	let mut app =
		recording("['create',2,'view'],['prop',2,'role','checkbox'],['insert',1,2,null],");

	assert!(app.engine.accessibility_activate(2));
	assert!(app.engine.semantics()[0].focused);
	app.key("Enter");
	app.key("Escape");
	assert!(app.key("Tab"));
	assert!(app.engine.semantics()[0].focused);
	let logs = app.record.borrow().logs.clone();

	assert_eq!(logs, ["click 2", "Enter 2", "click 2", "Escape 2", "Tab 1"]);
}

/// 無効な要素と見出しは、支援技術からもキーボードからも押せない。
#[test]
fn disabled_and_static_roles_cannot_be_pressed() {
	for ops in [
		"['prop',2,'role','heading'],",
		"['prop',2,'role','checkbox'],['prop',2,'disabled',true],",
	] {
		let mut app = recording(&format!("['create',2,'view'],{ops}['insert',1,2,null],"));

		assert!(!app.engine.accessibility_activate(2), "{ops}");
		assert!(!app.key("Tab"), "{ops}");
		assert!(
			!app.record
				.borrow()
				.logs
				.iter()
				.any(|log| log.contains("click"))
		);
	}
}

/// 支援技術の増減は、スライダーが受け取る上下の矢印キーと同じ操作になる。
#[test]
fn adjusting_a_slider_sends_arrow_keys() {
	let mut app = recording(
		"['create',2,'view'],['prop',2,'role','slider'],['insert',1,2,null],
		['create',3,'button'],['insert',1,3,null],",
	);

	assert!(app.engine.accessibility_adjust(2, true));
	assert!(app.engine.accessibility_adjust(2, false));
	assert!(!app.engine.accessibility_adjust(3, true));
	assert!(!app.engine.accessibility_adjust(99, true));
	assert_eq!(app.record.borrow().logs, ["ArrowUp 2", "ArrowDown 2"]);
	app.update(vec![], "view view{display:none}");
	assert!(!app.engine.accessibility_adjust(2, true));
}

/// 階層のある一覧の行は、深さ、開閉、選択を伝える。指定のない開閉と選択は、ないものとして扱う。
#[test]
fn tree_items_report_their_place() {
	let branch = only(
		"view",
		"['prop',2,'role','treeitem'],['prop',2,'aria-level',3],\
		['prop',2,'aria-expanded',false],['prop',2,'aria-selected',true],",
	);
	let leaf = only("view", "['prop',2,'role','treeitem'],");
	let state = |node: &SemanticsNode| (node.state.level, node.state.expanded, node.state.selected);

	assert_eq!(state(&branch), (Some(3), Some(false), Some(true)));
	assert_eq!(state(&leaf), (Some(1), None, None));

	let encoded = encode_semantics(&[branch]).unwrap();

	assert!(encoded.contains("\"role\":\"treeitem\""), "{encoded}");
	assert!(encoded.contains("\"level\":3"), "{encoded}");
}

/// 支援技術の開閉は、一覧の行では選ばずに左右の矢印キーになり、ほかの要素では押す操作になる。
#[test]
fn expanding_does_not_choose_a_tree_item() {
	let mut app = recording(
		"['create',2,'view'],['prop',2,'role','treeitem'],['prop',2,'aria-expanded',false],
		['insert',1,2,null],
		['create',3,'button'],['prop',3,'aria-expanded',true],['insert',1,3,null],
		['create',4,'button'],['insert',1,4,null],",
	);

	assert!(app.engine.accessibility_expand(2, true));
	// 既に閉じている行と、開閉しない要素は変えられない。
	assert!(!app.engine.accessibility_expand(2, false));
	assert!(!app.engine.accessibility_expand(4, true));
	assert!(!app.engine.accessibility_expand(99, true));
	assert!(app.engine.accessibility_expand(3, false));
	assert_eq!(app.record.borrow().logs, ["ArrowRight 2", "click 3"]);
}

/// Web と Android へは、指定された状態だけを同じ名前で渡す。
#[test]
fn encoded_states_use_aria_names() {
	let encode =
		|node| -> Value { serde_json::from_str(&encode_semantics(&[node]).unwrap()).unwrap() };
	let plain = encode(only("button", ""));

	assert_eq!(plain[0]["pressable"], true);
	assert!(plain[0].get("checked").is_none() && plain[0].get("live").is_none());
	let node = only(
		"button",
		"['prop',2,'role','checkbox'],['prop',2,'aria-checked','mixed'],['prop',2,'aria-live','polite'],",
	);
	let data = encode(node);

	assert_eq!(data[0]["role"], "checkbox");
	assert_eq!(data[0]["checked"], "mixed");
	assert_eq!(data[0]["live"], "polite");
	let slider = encode(only(
		"view",
		"['prop',2,'role','slider'],['prop',2,'aria-valuenow',5],",
	));

	assert_eq!(
		slider[0]["range"],
		serde_json::json!({ "min": 0.0, "max": 100.0, "now": 5.0 })
	);
}

/// 名前のある入れ物は役割を伝えつつ、中の部品もそのまま公開する。
#[test]
fn named_containers_keep_their_children() {
	for (name, role) in [
		("dialog", Role::Dialog),
		("tablist", Role::TabList),
		("tree", Role::Tree),
	] {
		let found: Vec<_> = nodes(
			"view",
			&format!(
				"['prop',2,'role','{name}'],['prop',2,'aria-label','設定'],['create',3,'button'],['insert',2,3,null],"
			),
		)
		.iter()
		.map(|node| (node.id, node.role))
		.collect();

		assert_eq!(found, [(2, role), (3, Role::Button)], "{name}");
	}
}

/// タブは End と Home で端へ移り、移った先を押す。矢印キーはアプリが使わなければ同じように届く。
#[test]
fn arrow_keys_move_between_tabs() {
	let mut app = recording(
		"['create',2,'button'],['prop',2,'role','tab'],['insert',1,2,null],
		['create',3,'button'],['prop',3,'role','tab'],['insert',1,3,null],",
	);

	app.key("Tab");
	app.key("End");
	app.key("Home");

	let logs = app.record.borrow().logs.clone();

	assert!(logs.iter().any(|log| log == "click 3"), "{logs:?}");
	assert!(logs.iter().any(|log| log == "click 2"), "{logs:?}");
}

/// `accessible` は、中の文字を一つにまとめて読ませるか、その要素だけを外す。
#[test]
fn accessible_groups_or_hides_an_element() {
	let children = "['create',3,'text'],['text',4,'東京'],\
		['insert',3,4,null],['insert',2,3,null],";
	let more = "['create',5,'text'],['text',6,'25度'],['insert',5,6,null],['insert',2,5,null],";
	let group = only(
		"view",
		&format!("{children}{more}['prop',2,'accessible',true],"),
	);
	let plain = only("view", &format!("{children}['prop',2,'accessible',false],"));
	let hidden = nodes("button", "['prop',2,'accessible',false],");

	assert_eq!((group.role, &*group.label), (Role::Group, "東京 25度"));
	assert!(!group.pressable);
	assert_eq!((plain.id, plain.role), (3, Role::Text));
	assert_eq!(hidden, Vec::new());
}

/// 更新中、言語、テスト用の名前、増減の可否を伝える。言語は外側の指定も使う。
#[test]
fn details_are_reported() {
	let node = only(
		"button",
		"['prop',1,'lang','en-US'],['prop',2,'aria-busy',true],['prop',2,'id','send'],
		['prop',2,'accessibilityActions','[{\"name\":\"increment\"},{\"name\":\"copy\",\"label\":\"複製\"}]'],",
	);
	let state = &node.state;

	assert!(state.busy && state.adjustable);
	assert_eq!(state.language.as_deref(), Some("en-US"));
	assert_eq!(state.identifier.as_deref(), Some("send"));
	assert_eq!(state.actions.len(), 1);
	assert_eq!(
		(&*state.actions[0].name, &*state.actions[0].label),
		("copy", "複製")
	);
}

/// `aria-labelledby` で別の要素の文字を名前にし、`aria-modal` と順の指定で読む範囲を変える。
#[test]
fn relations_change_names_and_order() {
	let two = "['create',3,'button'],['create',4,'button'],['prop',3,'id','a'],['prop',4,'id','b'],
		['prop',3,'aria-label','保存'],['insert',2,3,null],['insert',2,4,null],
		['prop',4,'aria-labelledby','a'],";
	let ids = |ops: &str| {
		let nodes = nodes("view", &format!("{two}{ops}"));

		nodes.iter().map(|node| node.id).collect::<Vec<_>>()
	};

	assert_eq!(nodes("view", two)[1].label, "保存");
	assert_eq!(ids(""), [3, 4]);
	assert_eq!(ids("['prop',4,'aria-modal',true],"), [4]);
	assert_eq!(
		ids("['prop',2,'accessibilityOrder','[\"b\",\"a\"]'],"),
		[4, 3]
	);
	// 読み上げから外した箱の中は、順に書いても読まない。
	let hidden = "['create',5,'view'],['prop',5,'aria-hidden',true],['insert',2,5,null],
		['insert',5,3,null],['prop',2,'accessibilityOrder','[\"b\",\"a\"]'],";

	assert_eq!(ids(hidden), [4]);
}

/// 押したときの関数を持つ要素は、押せると伝える。
#[test]
fn accessibility_tap_makes_an_element_pressable() {
	let node = only(
		"view",
		"['prop',2,'accessible',true],['prop',2,'onAccessibilityTap',true],",
	);

	assert!(node.pressable);
}

/// 一覧から消えた要素での「閉じる」は、祖先の関数を呼ばない。
#[test]
fn stale_elements_cannot_escape() {
	let ops = "['create',1,'view'],['prop',1,'onAccessibilityEscape',true],['create',2,'view'],
		['prop',2,'aria-hidden',true],['insert',1,2,null],['create',3,'button'],['insert',2,3,null],
		['root',1]";
	let mut app = App::with_ops(ops, "");

	assert!(!app.engine.accessibility_escape(3));
	assert!(!app.engine.accessibility_magic_tap(3));
}

/// 支援技術の操作はアプリに届き、用意していない操作は断る。
#[test]
fn accessibility_actions_reach_the_app() {
	let mut app = App::new();
	let code = "const v = globalThis.__ruvo;
		v.commit([['create',1,'view'],['prop',1,'onAccessibilityEscape',true],
		['create',2,'button'],['insert',1,2,null],
		['prop',2,'accessibilityActions','[{\"name\":\"copy\"},{\"name\":\"activate\"}]'],
		['create',3,'button'],['insert',1,3,null],['prop',3,'onAccessibilityTap',true],['root',1]]);
		v.onEvent((id, type, e) => console.log(type + ' ' + id + ' ' + (e?.actionName ?? '')));";

	app.update(vec![module("src/App.tsx", code)], "");
	assert!(app.engine.accessibility_action(2, "copy"));
	assert!(!app.engine.accessibility_action(2, "paste"));
	assert!(app.engine.accessibility_activate(2));
	assert!(app.engine.accessibility_activate(3));
	assert!(app.engine.accessibility_escape(3));
	assert_eq!(
		app.record.borrow().logs,
		[
			"accessibilityaction 2 copy",
			"accessibilityaction 2 activate",
			"accessibilitytap 3 ",
			"accessibilityescape 1 "
		]
	);
}

/// 読み上げの枠は、祖先と自分の `transform` で動いた後の、見えている位置にある。
#[test]
fn bounds_follow_transforms() {
	let mut app = recording(
		"['create',2,'view'],['insert',1,2,null],['create',3,'button'],['prop',3,'aria-label','削除'],
		['insert',2,3,null],",
	);
	let before = app.engine.semantics()[0].bounds;

	app.update(
		vec![],
		"view{width:100px;height:40px} view view{transform:translateX(-80px)} button{transform:scale(2)}",
	);

	let after = app.engine.semantics()[0].bounds;

	assert_eq!(
		(after.width, after.height),
		(before.width * 2.0, before.height * 2.0)
	);
	assert_eq!(after.x, before.x - 80.0 - before.width / 2.0);
	assert_eq!(after.y, before.y - before.height / 2.0);

	// 打ち消し合う回転では、枠が広がらない。
	app.update(
		vec![],
		"view{width:100px;height:40px} view view{transform:rotate(45deg)}
		button{width:100px;height:40px;transform:rotate(-45deg)}",
	);

	let undone = app.engine.semantics()[0].bounds;

	assert!((undone.width - 100.0).abs() < 0.01, "{undone:?}");
	assert!((undone.height - 40.0).abs() < 0.01, "{undone:?}");
}

/// 日時など名前のあるグループで、内側の複数の操作を個別に選べるようにする。
#[test]
fn named_group_exposes_its_fields_but_accessible_still_groups() {
	let fields = "['create',3,'button'],['prop',3,'aria-label','YYYY-MM-DD'],['insert',2,3,null],\
        ['create',4,'button'],['prop',4,'aria-label','HH:MM'],['insert',2,4,null],";
	let grouped = nodes("view", &format!("{fields}['prop',2,'accessible',true],"));
	assert_eq!(grouped.len(), 1);
	let date = nodes(
		"view",
		&format!("{fields}['prop',2,'role','group'],['prop',2,'aria-label','日時'],"),
	);
	let labels: Vec<_> = date.iter().map(|n| n.label.as_str()).collect();
	assert_eq!(labels, ["日時", "YYYY-MM-DD", "HH:MM"]);
	assert!(date[1].pressable && date[2].pressable);
}
