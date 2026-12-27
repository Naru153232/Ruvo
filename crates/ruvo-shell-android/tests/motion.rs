//! MotionEvent からポインターへの変換を確認する。

use ruvo_platform::PointerPhase::{Cancel, Down, Leave, Move, Up};
use ruvo_platform::{PointerButton, PointerEvent, PointerKind};
use ruvo_shell_android::motion::{Motion, Pointer, Pointers};

const FINGER: i32 = 1;
const MOUSE: i32 = 3;

/// 指を1本作る。
fn finger(id: i32, x: f32, y: f32) -> Pointer {
	Pointer {
		id,
		tool: FINGER,
		x,
		y,
		pen: Default::default(),
	}
}

/// 倍率2の画面での操作を作る。
fn motion(action: i32, index: usize, pointers: Vec<Pointer>) -> Motion {
	Motion {
		action,
		index,
		density: 2.0,
		size: (1000.0, 1000.0),
		pointers,
		..Motion::default()
	}
}

/// 比べやすいよう、番号、段階、位置だけを取り出す。
fn summary(events: &[PointerEvent]) -> Vec<(u64, ruvo_platform::PointerPhase, f32, f32)> {
	events.iter().map(|e| (e.id, e.phase, e.x, e.y)).collect()
}

/// 2本の指が別の番号を保ち、動いた指だけが通知される。
#[test]
fn tracks_two_fingers() {
	let mut pointers = Pointers::default();
	let a = pointers.translate(&motion(0, 0, vec![finger(0, 10.0, 20.0)]));
	let b = pointers.translate(&motion(
		5,
		1,
		vec![finger(0, 10.0, 20.0), finger(1, 40.0, 40.0)],
	));

	assert_eq!(summary(&a), [(a[0].id, Down, 5.0, 10.0)]);
	assert_eq!(summary(&b), [(b[0].id, Down, 20.0, 20.0)]);
	assert_ne!(a[0].id, b[0].id);

	let moved = pointers.translate(&motion(
		2,
		0,
		vec![finger(0, 10.0, 20.0), finger(1, 60.0, 40.0)],
	));

	assert_eq!(summary(&moved), [(b[0].id, Move, 30.0, 20.0)]);

	let up = pointers.translate(&motion(
		6,
		0,
		vec![finger(0, 10.0, 20.0), finger(1, 60.0, 40.0)],
	));

	assert_eq!(summary(&up), [(a[0].id, Up, 5.0, 10.0)]);
	let up = pointers.translate(&motion(1, 0, vec![finger(1, 60.0, 40.0)]));

	assert_eq!(summary(&up), [(b[0].id, Up, 30.0, 20.0)]);
}

/// 離した通知が届かなかった指は、次に最初の指が触れたときに取り消す。
#[test]
fn a_new_touch_cancels_lost_fingers() {
	let mut pointers = Pointers::default();
	let first = pointers.translate(&motion(0, 0, vec![finger(0, 10.0, 20.0)]))[0].id;
	let both = vec![finger(0, 10.0, 20.0), finger(1, 40.0, 40.0)];
	let second = pointers.translate(&motion(5, 1, both))[0].id;
	let next = pointers.translate(&motion(0, 0, vec![finger(0, 60.0, 60.0)]));
	let latest = next.last().unwrap().id;

	assert_eq!(
		summary(&next),
		[
			(first, Cancel, 5.0, 10.0),
			(second, Cancel, 20.0, 20.0),
			(latest, Down, 30.0, 30.0)
		]
	);
}

/// Android は指の番号を使い回すが、Engine には新しい番号を渡す。
#[test]
fn never_reuses_ids() {
	let mut pointers = Pointers::default();
	let first = pointers.translate(&motion(0, 0, vec![finger(0, 0.0, 0.0)]))[0].id;

	pointers.translate(&motion(1, 0, vec![finger(0, 0.0, 0.0)]));
	let second = pointers.translate(&motion(0, 0, vec![finger(0, 0.0, 0.0)]))[0].id;

	assert_ne!(first, second);
}

/// 中断では触れている指すべてを取り消す。
#[test]
fn cancels_every_finger() {
	let mut pointers = Pointers::default();
	let both = vec![finger(0, 0.0, 0.0), finger(1, 2.0, 2.0)];

	pointers.translate(&motion(0, 0, both[..1].to_vec()));
	pointers.translate(&motion(5, 1, both.clone()));
	let events = pointers.translate(&motion(3, 0, both.clone()));

	assert_eq!(
		events.iter().map(|e| e.phase).collect::<Vec<_>>(),
		[Cancel, Cancel]
	);
	assert!(pointers.translate(&motion(2, 0, both)).is_empty());
}

/// 手のひらと判定されて離れた指は、離したのではなく取り消しになる。
#[test]
fn palm_rejection_cancels() {
	let mut pointers = Pointers::default();

	pointers.translate(&motion(0, 0, vec![finger(0, 0.0, 0.0)]));
	let mut up = motion(1, 0, vec![finger(0, 0.0, 0.0)]);

	up.canceled = true;
	assert_eq!(pointers.translate(&up)[0].phase, Cancel);
}

/// マウスの DOWN と BUTTON_PRESS を二重に数えず、ボタンを区別する。
#[test]
fn mouse_buttons() {
	let mouse = |action, buttons, action_button| Motion {
		buttons,
		action_button,
		pointers: vec![Pointer {
			id: 0,
			tool: MOUSE,
			x: 10.0,
			y: 10.0,
			pen: Default::default(),
		}],
		..motion(action, 0, vec![])
	};
	let mut pointers = Pointers::default();
	let down = pointers.translate(&mouse(0, 1, 0));

	assert_eq!(
		(down.len(), down[0].phase, down[0].kind),
		(1, Down, PointerKind::Mouse)
	);
	assert!(pointers.translate(&mouse(11, 1, 1)).is_empty());
	let second = pointers.translate(&mouse(11, 3, 2));

	assert_eq!(second[0].button, PointerButton::Secondary);
	assert_eq!(pointers.translate(&mouse(12, 1, 2))[0].phase, Up);
	assert_eq!(
		pointers.translate(&mouse(12, 0, 1))[0].button,
		PointerButton::Primary
	);
	assert!(pointers.translate(&mouse(1, 0, 0)).is_empty());
}

/// 押す直前に届く HOVER_EXIT は無視し、画面の外へ出たときだけ伝える。
#[test]
fn mouse_leaves_only_outside() {
	let hover = |action, x| {
		motion(
			action,
			0,
			vec![Pointer {
				id: 0,
				tool: MOUSE,
				x,
				y: 5.0,
				pen: Default::default(),
			}],
		)
	};
	let mut pointers = Pointers::default();

	assert_eq!(pointers.translate(&hover(7, 10.0))[0].phase, Move);
	assert!(pointers.translate(&hover(10, 10.0)).is_empty());
	assert_eq!(pointers.translate(&hover(10, 1000.0))[0].phase, Leave);
}

/// Android の上向きの回転は、Engine では負の移動になる。
#[test]
fn scrolls() {
	let wheel = ruvo_shell_android::motion::wheel((20.0, 40.0), (1.0, 2.0), (64.0, 64.0), 2.0);

	assert_eq!((wheel.x, wheel.y), (10.0, 20.0));
	assert_eq!((wheel.delta_x, wheel.delta_y), (32.0, -64.0));
}
