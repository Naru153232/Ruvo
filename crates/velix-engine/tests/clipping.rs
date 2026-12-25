//! 切り抜きとスクロールが、及ぶべき要素と軸だけに及ぶことを確認する。
//! 期待する値は、同じ指定を Chromium で表示した結果と合わせてある。

mod common;

use common::App;
use velix_platform::{Command, Event, PointerKind, PointerPhase, Rect, WheelEvent};

/// 入れ子の要素を1列に並べた画面を作る。番号は、外側から 2、3、… と付ける。
fn nested(styles: &[&str], css: &str) -> App {
	let mut ops = "['create',1,'view'],['root',1]".to_owned();

	for (index, style) in styles.iter().enumerate() {
		let (id, parent) = (index + 2, index + 1);

		ops += &format!(
			",['create',{id},'view'],['prop',{id},'id','n{id}'],\
			['prop',{id},'style','flex:none;{style}'],['insert',{parent},{id},null]"
		);
	}

	App::with_ops(&ops, css)
}

/// 幅が 60px の四角形を塗るときに、根より内側で効いている切り抜きを返す。
fn clips_on_target(app: &mut App) -> Vec<Rect> {
	let mut open = Vec::new();

	for command in &app.engine.frame().commands {
		match command {
			Command::PushClip(shape) => open.push(shape.rect),
			Command::PopClip => {
				open.pop();
			}
			Command::Fill { shape, .. } if shape.rect.width == 60.0 => return open.split_off(1),
			_ => {}
		}
	}

	panic!("60px の四角形を描いていない");
}

const PARENT: &str = "margin:20px;width:40px;height:40px";
const CHILD: &str = "position:absolute;top:0;left:0;width:60px;height:60px;background:red";

/// `position: absolute` の子は、基準になる祖先より内側の切り抜きを受けない。
#[test]
fn absolute_children_escape_parents_that_are_not_their_basis() {
	for (extra, clipped) in [
		("overflow:hidden", false),
		("overflow:auto", false),
		("overflow:clip", false),
		("overflow:hidden;position:relative", true),
		("overflow:hidden;transform:scale(1)", true),
		// 重ね合わせの範囲を作っても、位置の基準にはならない。
		("overflow:hidden;opacity:.5", false),
	] {
		let parent = format!("{PARENT};{extra}");
		let mut app = nested(&[&parent, CHILD], "");

		assert_eq!(clips_on_target(&mut app).len(), clipped as usize, "{extra}");
	}

	// 並びの中の子は、これまでどおり切り抜く。
	let parent = format!("{PARENT};overflow:hidden");
	let mut app = nested(&[&parent, "width:60px;height:60px;background:red"], "");

	assert_eq!(
		clips_on_target(&mut app),
		[Rect::new(20.0, 20.0, 40.0, 40.0)]
	);
}

/// 切り抜く要素の中の半透明の範囲は切り抜き、その中の `absolute` だけを切り抜かない。
#[test]
fn only_the_escaping_part_of_a_faded_group_is_unclipped() {
	let outer = format!("{PARENT};overflow:hidden");
	let group = "opacity:.5;width:50px;height:50px;background:blue";
	let mut app = nested(&[&outer, group, CHILD], "");
	let mut open = 0;
	let mut fades = 0;
	let mut seen = Vec::new();

	for command in &app.engine.frame().commands {
		match command {
			Command::PushClip(_) => open += 1,
			Command::PopClip => open -= 1,
			Command::PushOpacity(_) => fades += 1,
			Command::PopOpacity => fades -= 1,
			Command::Fill { shape, .. } => seen.push((shape.rect.width, open, fades)),
			_ => {}
		}
	}

	// 根の切り抜きを1つ含む。どちらも半透明のまま。
	assert_eq!(seen, [(50.0, 2, 1), (60.0, 1, 1)]);
}

/// `overflow-x: clip` と `overflow-y: clip` は、その軸だけを切り抜く。
#[test]
fn clip_affects_only_its_own_axis() {
	let clip = |extra: &str| {
		let parent = format!("{PARENT};border-radius:10px;{extra}");
		let mut app = nested(&[&parent, "width:60px;height:60px;background:red"], "");

		clips_on_target(&mut app)[0]
	};
	let (across, down) = (clip("overflow-x:clip"), clip("overflow-y:clip"));

	assert_eq!((across.x, across.width), (20.0, 40.0));
	assert!(across.y < -1000.0 && across.bottom() > 1000.0);
	assert_eq!((down.y, down.height), (20.0, 40.0));
	assert!(down.x < -1000.0 && down.right() > 1000.0);

	let both = Rect::new(20.0, 20.0, 40.0, 40.0);

	assert_eq!(clip("overflow:clip"), both);
	assert_eq!(clip("overflow-y:hidden"), both);
	assert_eq!(clip("overflow-x:clip;overflow-y:hidden"), both);
}

/// 点の下の要素も、描いた範囲と同じ切り抜きで選ぶ。
#[test]
fn hit_testing_uses_the_same_clips() {
	let hovers = |extra: &str, child: &str, x: f32, y: f32| {
		let parent = format!("{PARENT};{extra}");
		let mut app = nested(&[&parent, child], "#n3:hover{opacity:.5}");

		app.pointer(PointerKind::Mouse, PointerPhase::Move, x, y);
		(app.engine.frame().commands.iter())
			.any(|command| matches!(command, Command::PushOpacity(_)))
	};
	let wide = "width:60px;height:60px";

	assert!(hovers("overflow:hidden", CHILD, 5.0, 5.0));
	assert!(!hovers("overflow:hidden", wide, 70.0, 30.0));
	assert!(hovers("overflow-y:clip", wide, 70.0, 30.0));
	assert!(!hovers("overflow-y:clip", wide, 30.0, 70.0));
	assert!(hovers("overflow-x:clip", wide, 30.0, 70.0));
	assert!(!hovers("overflow-x:clip", wide, 70.0, 30.0));
}

/// 基準の内側にあるスクロールは、`absolute` の子を動かさず、その大きさも数えない。
#[test]
fn absolute_children_do_not_scroll_with_skipped_parents() {
	let wheel = |app: &mut App, x: f32, y: f32| {
		app.engine.handle(Event::Wheel(WheelEvent {
			x,
			y,
			delta_x: 0.0,
			delta_y: 30.0,
		}))
	};
	let scroller = "width:80px;height:80px;overflow:auto";
	let child = "position:absolute;top:10px;left:100px;width:60px;height:60px;background:red";
	let mut app = nested(
		&[scroller, "width:50px;height:300px;background:blue", child],
		"#n4:hover{width:70px !important}",
	);

	assert!(wheel(&mut app, 30.0, 60.0));
	assert_eq!(
		app.boxes(),
		[[0.0, -30.0, 50.0, 300.0], [100.0, 10.0, 60.0, 60.0]]
	);

	// 描いた位置で選べて、その上のホイールは、中身の動かない親には渡らない。
	app.pointer(PointerKind::Mouse, PointerPhase::Move, 110.0, 15.0);
	assert_eq!(app.boxes()[1], [100.0, 10.0, 70.0, 60.0]);
	assert!(!wheel(&mut app, 110.0, 15.0));

	let tall = "position:absolute;top:0;left:0;width:60px;height:300px";
	let mut app = nested(&[scroller, tall], "");

	assert!(!wheel(&mut app, 30.0, 60.0));
}
