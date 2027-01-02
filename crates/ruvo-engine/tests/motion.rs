//! CSS の `transition` と `animation` の停止、逆戻り、表示の切り替えを、画面の位置で検証する。
mod common;

use common::App;
use ruvo_platform::{Event, Viewport};

/// 動く要素に共通の CSS。
const CSS: &str = "view{width:20px;height:20px}
	.a,.t{position:absolute;left:0;background:red}
	.a{animation:k 1s linear infinite}
	.once{animation:k 1s linear both}
	.end{animation:k 1s linear forwards}
	.late{animation-delay:100ms}
	.p{animation-play-state:paused}
	.t{transition:left 1s linear}
	.now{transition:none}
	.c{color:red}
	.on,.o .t{left:100px}
	.h{display:none}
	@keyframes k{from{left:0}to{left:100px}}";

/// 外側の要素 1、その中の 3、動く要素 2 を作る。
/// キーを押すたびに、`target` のクラスを `classes` の次の値にする。
fn app(class: &str, target: u32, classes: &[&str]) -> App {
	let mut app = App::new();
	let code = format!(
		"const v = globalThis.__ruvo, list = {classes:?};
		v.commit([['create',1,'view'],['create',3,'view'],['create',2,'view'],
			['prop',2,'class','{class}'],['insert',3,2,null],['insert',1,3,null],['root',1]]);
		v.onEvent((id, type) => {{
			if (type === 'keydown') v.commit([['prop',{target},'class',list.shift()]]);
		}});"
	);

	app.update(vec![common::module("src/App.tsx", &code)], CSS);
	assert_eq!(app.errors(), Vec::<String>::new());
	app
}

/// 次のクラスに変えて描く。
fn next(app: &mut App) {
	app.key("x");
	app.engine.frame();
}

/// 動く要素の左端を、整数に丸めて返す。見えなければ `None`。
fn left(app: &mut App) -> Option<i32> {
	app.boxes().last().map(|rect| rect[0].round() as i32)
}

/// 止めたアニメーションは、ほかの変更があっても動かず、止めた所から続く。
#[test]
fn paused_animations_resume_where_they_stopped() {
	let mut app = app("a", 2, &["a p", "a p c", "a", "a p", "a"]);

	app.advance(300.0);
	next(&mut app);
	app.advance(200.0);
	assert_eq!(left(&mut app), Some(30));
	next(&mut app);
	assert_eq!(left(&mut app), Some(30));
	next(&mut app);
	app.advance(100.0);
	assert_eq!(left(&mut app), Some(40));

	// 2 回目の停止でも、止めていた時間を重ねて数えない。
	next(&mut app);
	app.advance(5000.0);
	next(&mut app);
	app.advance(100.0);
	assert_eq!(left(&mut app), Some(50));
}

/// 始まる前に止めると、フレームを求め続けず、再開すると残りの待ち時間から続く。
#[test]
fn animations_paused_during_the_delay_stay_idle() {
	let mut app = app("a late", 2, &["a late p", "a late"]);

	app.advance(50.0);
	next(&mut app);
	app.record.borrow_mut().frame_requested = false;
	app.advance(500.0);
	assert!(!app.record.borrow().frame_requested);
	next(&mut app);
	app.advance(150.0);
	assert_eq!(left(&mut app), Some(10));
}

/// 動きが終わっても、別の属性の変更やメモリ警告で `forwards` の最終位置を失わない。
#[test]
fn finished_animations_keep_their_fill_until_removed() {
	let mut app = app("a end", 2, &["a end c", "a end", ""]);

	app.advance(1500.0);
	assert_eq!(left(&mut app), Some(100));
	app.engine.handle(ruvo_platform::Event::MemoryWarning);
	next(&mut app);
	assert_eq!(left(&mut app), Some(100));
	next(&mut app);
	assert_eq!(left(&mut app), Some(100));
	next(&mut app);
	assert_eq!(left(&mut app), None);
}

/// 遷移を何度逆向きにしても、残りの距離に合う速さで動く。
#[test]
fn transitions_reversed_twice_keep_their_speed() {
	let mut app = app("t", 2, &["t on", "t", "t on"]);

	next(&mut app);
	app.advance(500.0);
	assert_eq!(left(&mut app), Some(50));
	next(&mut app);
	app.advance(250.0);
	assert_eq!(left(&mut app), Some(25));
	next(&mut app);
	app.advance(375.0);
	assert_eq!(left(&mut app), Some(63));
	app.advance(375.0);
	assert_eq!(left(&mut app), Some(100));
}

/// 祖先を隠してから見せると、終わったアニメーションも始めから動く。
#[test]
fn animations_restart_when_an_ancestor_is_shown_again() {
	let mut app = app("a once", 3, &["h", ""]);

	app.advance(1500.0);
	assert_eq!(left(&mut app), Some(100));
	next(&mut app);
	assert_eq!(left(&mut app), None);
	app.advance(100.0);
	next(&mut app);
	assert_eq!(left(&mut app), Some(0));
	app.advance(300.0);
	assert_eq!(left(&mut app), Some(30));
}

/// 自分を隠してから見せたときも、アニメーションは始めから動く。隠れている間は動かさない。
#[test]
fn animations_restart_when_the_element_is_shown_again() {
	let mut app = app("a", 2, &["a h", "a"]);

	app.advance(500.0);
	next(&mut app);
	app.record.borrow_mut().frame_requested = false;
	app.advance(200.0);
	assert!(!app.record.borrow().frame_requested);
	next(&mut app);
	app.advance(300.0);
	assert_eq!(left(&mut app), Some(30));
}

/// 祖先が隠れている間と、見せるのと同時に変わった値には、遷移せずすぐになる。
#[test]
fn values_changed_while_hidden_do_not_transition() {
	for classes in [&["h", "o"][..], &["h", "h o", "o"]] {
		let mut app = app("t", 3, classes);

		for _ in classes {
			next(&mut app);
			app.advance(100.0);
		}

		assert_eq!(left(&mut app), Some(100), "{classes:?}");
	}
}

/// 遷移の途中で祖先を隠すと、遷移はそこで終わる。見せた後の変更は、また遷移する。
#[test]
fn hiding_an_ancestor_ends_its_transitions() {
	let mut app = app("t", 3, &["o", "o h", "o", ""]);

	next(&mut app);
	app.advance(300.0);
	assert_eq!(left(&mut app), Some(30));
	next(&mut app);
	next(&mut app);
	assert_eq!(left(&mut app), Some(100));
	next(&mut app);
	app.advance(300.0);
	assert_eq!(left(&mut app), Some(70));
}

/// 遷移の途中で `transition` の指定をなくして値を変えると、すぐ新しい値になる。
#[test]
fn removing_the_transition_cancels_it() {
	let mut app = app("t", 2, &["t on", "t now"]);

	next(&mut app);
	app.advance(300.0);
	assert_eq!(left(&mut app), Some(30));
	next(&mut app);
	assert_eq!(left(&mut app), Some(0));
}

/// `@container` で決まる値は、最初の表示と、隠した後の表示では遷移しない。
/// 表示中に容器の幅が変わったときは遷移する。
#[test]
fn container_values_transition_only_while_shown() {
	let css = ".w{width:300px;height:20px;container-type:inline-size}
		.n{width:100px} .h{display:none}
		.t{position:absolute;left:0;width:20px;height:20px;background:red}
		.t{transition:left 1s linear}
		@container (min-width:200px){.t{left:100px}}";
	let code = "const v = globalThis.__ruvo, list = ['w n', 'w n h', 'w', 'w h', 'w'];
		v.commit([['create',1,'view'],['create',3,'view'],['create',2,'view'],
			['prop',3,'class','w'],['prop',2,'class','t'],
			['insert',3,2,null],['insert',1,3,null],['root',1]]);
		v.onEvent((id, type) => {
			if (type === 'keydown') v.commit([['prop',3,'class',list.shift()]]);
		});";
	let mut app = App::new();

	app.update(vec![common::module("src/App.tsx", code)], css);
	assert_eq!(left(&mut app), Some(100));
	app.advance(300.0);
	assert_eq!(left(&mut app), Some(100));

	next(&mut app);
	app.advance(300.0);
	assert_eq!(left(&mut app), Some(70));
	app.advance(1000.0);
	assert_eq!(left(&mut app), Some(0));

	// 隠している間に容器が広がっても、見せたらすぐ新しい値になる。
	for _ in 0..2 {
		next(&mut app);
		next(&mut app);
		assert_eq!(left(&mut app), Some(100));
		app.advance(300.0);
		assert_eq!(left(&mut app), Some(100));
	}
}

/// 動きの軽減を切り替える。
fn reduce(app: &mut App, reduced_motion: bool) {
	app.engine.handle(Event::Viewport(Viewport {
		reduced_motion,
		..Viewport::new(400.0, 300.0, 1.0)
	}));
	app.engine.frame();
}

/// 見た目の変わらない待ち時間の間は描画を求めず、始まる時刻だけを頼む。
#[test]
fn delays_wait_without_frames() {
	let mut app = app("a late", 2, &[]);

	app.record.borrow_mut().frame_requested = false;
	app.advance(60.0);
	assert!(!app.record.borrow().frame_requested);
	assert_eq!(app.record.borrow().wake, Some(100.0));
	app.advance(40.0);
	assert!(app.record.borrow().frame_requested);
	app.advance(100.0);
	assert_eq!(left(&mut app), Some(10));
}

/// 待ち時間の間に要素を消すと、起こす依頼も取り消す。
#[test]
fn removing_a_waiting_element_cancels_its_wake() {
	let mut app = app("a late", 2, &["h"]);

	next(&mut app);
	assert_eq!(app.record.borrow().wake, None);
	app.record.borrow_mut().frame_requested = false;
	app.advance(500.0);
	assert!(!app.record.borrow().frame_requested);
}

/// 動きの軽減では、遷移と回数の決まった動きを終わらせ、無限の繰り返しを始まりに止める。
#[test]
fn reduced_motion_shows_the_final_state() {
	for (class, classes, expected) in [
		("t", &["t on"][..], Some(100)),
		("a once", &[], Some(100)),
		("a", &[], Some(0)),
	] {
		let mut app = app(class, 2, classes);

		if !classes.is_empty() {
			next(&mut app);
		}

		app.advance(300.0);
		assert_eq!(left(&mut app), Some(30));
		reduce(&mut app, true);
		assert_eq!(left(&mut app), expected, "{class}");
		app.record.borrow_mut().frame_requested = false;
		app.advance(1000.0);
		assert_eq!(left(&mut app), expected, "{class}");
		assert!(!app.record.borrow().frame_requested);
	}

	// 軽減を解くと、無限の繰り返しは始まりから続く。
	let mut app = app("a", 2, &[]);

	reduce(&mut app, true);
	app.advance(5000.0);
	reduce(&mut app, false);
	app.advance(100.0);
	assert_eq!(left(&mut app), Some(10));
}
