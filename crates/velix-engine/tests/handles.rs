//! 消した要素や知らない要素の番号を受け取っても、画面を壊さないことを確認する。

mod common;

use common::{App, module};
use velix_platform::{PointerKind, PointerPhase};

/// 1が根、2が文字の枠、3が文字列。
const SCREEN: &str = "['create',1,'view'],['create',2,'text'],['text',3,'残る'],
	['insert',2,3,null],['insert',1,2,null],['root',1]";

/// 画面を作った後に、キーを押すたび `ops` を送るアプリを始める。
fn app(ops: &str) -> App {
	let mut app = App::new();
	let code = format!(
		"const {{ commit, onEvent }} = globalThis.__velix;
		commit([{SCREEN}]);
		onEvent((id, type) => {{
			if (type === 'keydown') {{
				commit([{ops}]);
			}}
		}});"
	);

	app.update(vec![module("src/App.tsx", &code)], "");
	assert_eq!(app.texts(), ["残る"]);

	app
}

/// 描画、当たり判定、読み上げの一覧をすべて動かす。
fn exercise(app: &mut App) {
	for phase in [PointerPhase::Move, PointerPhase::Down, PointerPhase::Up] {
		app.pointer(PointerKind::Mouse, phase, 5.0, 5.0);
	}

	app.engine.semantics();
	app.engine.frame();
}

/// 消した番号、作っていない番号、扱えない番号を使う操作が、他の要素に影響しない。
#[test]
fn unknown_and_removed_ids_are_ignored() {
	let mut app = app(
		"['create',9,'view'],['insert',1,9,null],['remove',9],['remove',9],
		['setText',9,'x'],['prop',9,'class','x'],['insert',1,9,null],['insert',9,2,null],['root',9],
		['setText',404,'x'],['prop',404,'style','color:red'],['remove',404],['insert',404,2,null],
		['insert',1,404,2],['root',404],['create',0,'view'],['insert',1,0,null],['root',0],
		['remove',-1],['remove',1.5],['remove','1'],['remove'],['create',18446744073709551615]",
	);

	for _ in 0..2 {
		app.key("a");
		exercise(&mut app);
	}

	assert_eq!(app.texts(), ["残る"]);
	assert_eq!(app.errors(), Vec::<String>::new());
}

/// 循環する親子、文字列への挿入、文字列を根にする操作、番号の二重使用を受け付けない。
#[test]
fn invalid_relations_are_ignored() {
	let mut app = app(
		"['insert',1,1,null],['insert',2,1,null],['insert',3,2,null],['root',3],
		['create',2,'view'],['text',1,'x']",
	);

	app.key("a");
	exercise(&mut app);

	assert_eq!(app.texts(), ["残る"]);
}

/// 根を含む要素を消したら、根の番号も無効になり、新しい根を置ける。
#[test]
fn removing_an_ancestor_releases_the_root() {
	let mut app = app("['create',10,'view'],['insert',10,1,null],['remove',10]");

	app.key("a");
	exercise(&mut app);

	assert_eq!(app.texts(), Vec::<String>::new());

	let code = "globalThis.__velix.commit([['create',20,'text'],['text',21,'新しい画面'],
		['insert',20,21,null],['root',20]]);";

	app.update(vec![module("src/App.tsx", code)], "");
	exercise(&mut app);

	assert_eq!(app.texts(), ["新しい画面"]);
}
