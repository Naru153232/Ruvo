//! 描画の省略と、後からの変更が、最初から作った画面と同じ結果になることを確認する。

mod common;

use common::{App, module};
use velix_platform::Color;

/// 根の中に `outer`、その中に `inner` と文字列、`outer` の後に高さ10の要素を置く。
fn nested(outer: &str, inner: &str) -> App {
	let ops = format!(
		"['create',1,'view'],['root',1],['prop',1,'style','display:block'],
		['create',2,'view'],['prop',2,'style','{outer}'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'style','{inner}'],['insert',2,3,null],
		['text',4,'hello'],['insert',3,4,null],
		['create',5,'view'],['prop',5,'style','height:10px;background:red'],['insert',1,5,null]"
	);

	App::with_ops(&ops, "")
}

/// 作った後に命令を送る。
fn commit(app: &mut App, ops: &str) {
	let code = format!("globalThis.__velix.commit([{ops}])");

	app.update(vec![module("src/App.tsx", &code)], "");
	assert_eq!(app.errors(), Vec::<String>::new());
}

/// 描画命令を、比べられる文字列にする。
fn scene(app: &mut App) -> String {
	format!("{:?}", app.engine.frame().commands)
}

/// `item` を `wrapper` の中に置き、`root` のスタイルの画面で描いた枠を返す。
fn wrapped(root: &str, wrapper: &str, item: &str) -> Vec<[f32; 4]> {
	let ops = format!(
		"['create',1,'view'],['prop',1,'style','{root}'],['root',1],
		['create',2,'view'],['prop',2,'style','{wrapper}'],['insert',1,2,null],
		['create',3,'view'],['prop',3,'style','{item};background:red'],['insert',2,3,null]"
	);

	App::with_ops(&ops, "").boxes()
}

/// 親の枠が切り抜く範囲に入らなくても、はみ出した子を描くことを確認する。
#[test]
fn children_outside_their_parent_are_drawn() {
	let size = "width:50px;height:50px";
	let absolute = format!("position:absolute;top:20px;left:20px;{size}");

	// 大きさ0の親が、上端に接している。
	assert_eq!(wrapped("", "", &absolute), [[20.0, 20.0, 50.0, 50.0]]);

	// 親は下端より下にあり、子は上へはみ出す。
	let raised = format!("position:relative;top:-80px;flex:none;{size}");

	assert_eq!(
		wrapped("padding-top:300px", "height:40px;flex:none", &raised),
		[[0.0, 220.0, 50.0, 50.0]]
	);

	// 親は右端より右にあり、子は左へはみ出す。
	let left = format!("position:relative;left:-80px;{size}");

	assert_eq!(
		wrapped("", "width:40px;margin-left:400px", &left),
		[[320.0, 0.0, 50.0, 50.0]]
	);
}

/// 範囲に入らない要素は描かず、変形や影で入る要素は描くことを確認する。
#[test]
fn only_reachable_children_are_drawn() {
	let below = "position:absolute;top:320px;left:0;width:50px;height:50px";
	let drawn = |extra: &str| !wrapped("", "", &format!("{below};{extra}")).is_empty();

	assert!(!drawn(""));
	assert!(!drawn("transform:translate(0,10px)"));
	assert!(!drawn("filter:blur(2px)"));
	assert!(!drawn("box-shadow:0 0 10px black"));
	assert!(drawn("transform:translate(0,-30px)"));
	assert!(drawn("filter:blur(10px)"));
	assert!(drawn("box-shadow:0 -30px 10px black"));

	// 自分で切り抜く親からは、はみ出さない。
	let clipped = wrapped(
		"padding-top:300px",
		"height:40px;overflow:hidden",
		"margin-top:-80px;height:50px",
	);

	assert!(clipped.is_empty());
}

/// `display` を後から変えても、最初からそのスタイルで作った画面と同じになることを確認する。
#[test]
fn changed_display_rebuilds_the_outer_paragraph() {
	let block = "display:block;height:40px;background:blue";
	let styles = [
		"display:inline;background:blue",
		"display:inline-block;background:blue",
		block,
		"display:flex;height:30px;background:blue",
		"display:none",
	];

	for outer in ["display:inline", "display:block", "display:flex"] {
		for from in styles {
			for to in styles {
				let mut app = nested(outer, from);

				commit(&mut app, &format!("['prop',3,'style','{to}']"));
				assert_eq!(
					scene(&mut app),
					scene(&mut nested(outer, to)),
					"{outer} の中で {from} から {to}"
				);
			}

			// 親の `display` も、子を段落に入れるかを決める。
			let mut app = nested(outer, from);

			commit(&mut app, "['prop',2,'style','display:inline']");
			assert_eq!(
				scene(&mut app),
				scene(&mut nested("display:inline", from)),
				"親を {outer} から inline にして、子は {from}"
			);
		}
	}

	let mut app = nested("display:inline", "display:inline");

	commit(&mut app, &format!("['prop',3,'style','{block}']"));
	assert_eq!(
		app.boxes(),
		[[0.0, 0.0, 50.0, 40.0], [0.0, 40.0, 400.0, 10.0]]
	);
}

/// `display: inline` の要素の文字の大きさと色を変えると、外側の段落に反映することを確認する。
#[test]
fn inline_text_style_reaches_the_outer_paragraph() {
	let mut app = nested("display:inline", "display:inline");

	commit(&mut app, "['prop',3,'style','display:inline;color:#f00']");
	let red = format!("{:?}", Color::rgba(1.0, 0.0, 0.0, 1.0));

	assert!(scene(&mut app).contains(&red));

	commit(
		&mut app,
		"['prop',3,'style','display:inline;font-size:30px']",
	);
	assert_eq!(
		scene(&mut app),
		scene(&mut nested(
			"display:inline",
			"display:inline;font-size:30px"
		))
	);
}

/// SDK はルートの部品が要素一つを返さない間だけ `view` で囲む。囲んでも外しても、最初から
/// その形で作った画面と同じ結果になることを確認する。
#[test]
fn the_root_can_be_wrapped_and_unwrapped() {
	let first = "['create',1,'view'],['prop',1,'style','background:red'],['text',2,'hello'],
		['insert',1,2,null]";
	let second = "['create',3,'view'],['prop',3,'style','height:10px;background:blue']";
	let wrap = "['create',9,'view'],['insert',9,1,null],['insert',9,3,null],['root',9]";
	let alone = format!("{first},['root',1]");
	let mut app = App::with_ops(&alone, "");
	let single = scene(&mut app);

	commit(&mut app, &format!("{second},{wrap}"));
	let both = scene(&mut app);

	assert_eq!(
		both,
		scene(&mut App::with_ops(&format!("{first},{second},{wrap}"), ""))
	);
	assert_ne!(both, single);

	commit(&mut app, "['root',1],['remove',3],['remove',9]");
	assert_eq!(scene(&mut app), single);
	assert_eq!(scene(&mut App::with_ops(&alone, "")), single);
}
