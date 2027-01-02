//! CSS の終了・取り消しと、退場する要素の子孫を含めた完了通知を検証する。
mod common;

use common::{App, module};
use ruvo_platform::{Event, Lifecycle, Viewport};

/// 要素 2 で個別の動きを購読し、外側の要素 1 で全体を待てるようにする。
/// キーを押すたびに 1 組の変更を反映する。3 は 2 の子、4 は 2 の兄弟。
fn observing(css: &str, initial: &str, updates: &str) -> App {
	let mut app = App::new();
	let code = format!(
		r#"
		const v = globalThis.__ruvo, updates = [{updates}];
		if (!v.hostInfo.motionEnd) throw new Error('motionEnd');
		v.commit([
			['create',1,'view'],['create',2,'view'],['create',3,'view'],['create',4,'view'],
			['insert',1,2,null],['insert',2,3,null],['insert',1,4,null],['root',1],
			['prop',1,'onMotionEnd',true],['prop',2,'class','item'],
			['prop',2,'onAnimationEnd',true],['prop',2,'onAnimationCancel',true],
			['prop',2,'onTransitionEnd',true],['prop',2,'onTransitionCancel',true],
			['prop',3,'class','child'],['prop',4,'class','sibling'],{initial}
		]);
		v.onEvent((id, type, event) => {{
			if (type === 'keydown') {{
				v.commit(updates.shift());
			}} else if (type === 'motionend') {{
				console.log([id, type, event.token].join('/'));
			}} else if (type.startsWith('animation') || type.startsWith('transition')) {{
				console.log([id, type, event.animationName || event.propertyName,
					event.elapsedTime, event.pseudoElement].join('/'));
			}}
		}});
		"#
	);
	let css = format!("@keyframes fade{{from{{opacity:1}}to{{opacity:0}}}} {css}");

	app.update(vec![module("src/App.tsx", &code)], &css);
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	app
}

/// 次の指定を反映して描画する。
fn next(app: &mut App) {
	app.key("x");
	app.engine.frame();
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// 同名でも別々に再生し、最終位置の保持やスタイルの再計算では二度送らない。
#[test]
fn duplicate_names_finish_individually_without_repeating_after_restyle() {
	let mut app = observing(
		".item{animation:fade 200ms 100ms 2.5 both,fade 1s both}",
		"['prop',1,'data-ruvo-motion-end',7]",
		"[['prop',2,'style','color:red']],[['prop',2,'class','']]",
	);

	app.advance(599.0);
	assert!(app.record.borrow().logs.is_empty());
	app.advance(1.0);
	assert_eq!(app.record.borrow().logs, ["2/animationend/fade/0.5/"]);
	next(&mut app);
	app.advance(400.0);
	next(&mut app);
	app.advance(1000.0);
	assert_eq!(
		app.record.borrow().logs,
		[
			"2/animationend/fade/0.5/",
			"2/animationend/fade/1/",
			"1/motionend/7"
		]
	);
}

/// 待ち時間は終了の秒数に入れず、原点の両軸は同じプロパティとしてまとめる。
#[test]
fn transitions_finish_per_property_including_delayed_ones() {
	let mut app = observing(
		".item{transform-origin:0px 0px;transition:opacity 400ms linear 250ms,transform-origin 500ms}
		.on{opacity:0;transform-origin:10px 20px}",
		"",
		"[['prop',2,'class','item on'],['prop',1,'data-ruvo-motion-end',1]]",
	);

	next(&mut app);
	app.advance(500.0);
	assert_eq!(
		app.record.borrow().logs,
		["2/transitionend/transform-origin/0.5/"]
	);
	app.advance(149.0);
	assert_eq!(app.record.borrow().logs.len(), 1);
	app.advance(1.0);
	assert_eq!(
		app.record.borrow().logs,
		[
			"2/transitionend/transform-origin/0.5/",
			"2/transitionend/opacity/0.4/",
			"1/motionend/1"
		]
	);
}

/// 途中で戻した遷移の終了は、戻り終わったときの 1 回だけ。
#[test]
fn reversing_and_removing_a_transition_cancel_the_previous_run() {
	let mut app = observing(
		".item{transition:opacity 1s linear}.on{opacity:0}",
		"",
		"[['prop',2,'class','item on']],[['prop',2,'class','item']],
		[['prop',2,'class','item on']],[['prop',2,'class','on']]",
	);

	next(&mut app);
	app.advance(250.0);
	next(&mut app);
	app.advance(250.0);
	next(&mut app);
	app.advance(500.0);
	next(&mut app);
	app.advance(1000.0);
	assert_eq!(
		app.record.borrow().logs,
		[
			"2/transitioncancel/opacity/0.25/",
			"2/transitionend/opacity/0.25/",
			"2/transitioncancel/opacity/0.5/"
		]
	);
}

/// 子の長い遅延を待つ。無限・停止中のものと、監視対象の外の遷移は待たない。
#[test]
fn a_subtree_waits_only_for_its_own_finite_motion() {
	let mut app = observing(
		".item{animation:fade 200ms infinite,fade 2s paused}
		.child{animation:fade 200ms 4s both}.sibling{animation:fade 30s}",
		"['prop',2,'data-ruvo-motion-end',10],['prop',2,'onMotionEnd',true]",
		"[['prop',2,'data-ruvo-motion-end',11]],
		[['prop',2,'data-ruvo-motion-end',11]],[['prop',2,'data-ruvo-motion-end',12]]",
	);

	app.advance(100.0);
	next(&mut app);
	app.advance(4099.0);
	assert!(app.record.borrow().logs.is_empty());
	app.advance(1.0);
	next(&mut app);
	assert_eq!(app.record.borrow().logs, ["2/motionend/11"]);
	next(&mut app);
	assert_eq!(
		app.record.borrow().logs,
		["2/motionend/11", "2/motionend/12"]
	);
}

/// 祖先を隠したり途中で指定を外したりした動きは、終了扱いにしない。
#[test]
fn hiding_and_removing_an_animation_cancel_it() {
	let mut app = observing(
		".item{animation:fade 1s 100ms}.hidden{display:none}",
		"['prop',1,'data-ruvo-motion-end',1]",
		"[['prop',1,'class','hidden']],[['prop',1,'class','']],[['prop',2,'class','']]",
	);

	app.advance(50.0);
	next(&mut app);
	next(&mut app);
	app.advance(600.0);
	next(&mut app);
	app.advance(2000.0);
	assert_eq!(
		app.record.borrow().logs,
		[
			"2/animationcancel/fade/0/",
			"1/motionend/1",
			"2/animationcancel/fade/0.5/"
		]
	);
}

/// 退場を取り消した後や要素の破棄後に元の待ち先を呼ばない。
#[test]
fn withdrawn_requests_and_removed_nodes_are_forgotten() {
	let mut app = observing(
		".item{animation:fade 1s}",
		"['prop',1,'data-ruvo-motion-end',1],['prop',2,'data-ruvo-motion-end',2],
		['prop',2,'onMotionEnd',true]",
		"[['prop',1,'data-ruvo-motion-end',null],['remove',2]]",
	);

	next(&mut app);
	app.advance(2000.0);
	assert!(app.record.borrow().logs.is_empty());
}

/// 背面の明示的な撮影で再生時間を過ぎた場合も、復帰の最初の描画でだけ知らせる。
#[test]
fn background_completion_is_delivered_on_resume() {
	let mut app = observing(
		".item{animation:fade 1s -250ms}",
		"['prop',1,'data-ruvo-motion-end',9]",
		"",
	);

	app.engine.handle(Event::Lifecycle(Lifecycle::Background));
	app.advance(750.0);
	app.engine.snapshot_frame();
	assert!(app.record.borrow().logs.is_empty());
	app.engine.handle(Event::Lifecycle(Lifecycle::Active));
	app.engine.frame();
	app.advance(5000.0);
	assert_eq!(
		app.record.borrow().logs,
		["2/animationend/fade/1/", "1/motionend/9"]
	);
}

/// 動きの軽減では、全部の回数を終えたものとして一度だけ知らせ、退場の待ちも終える。
#[test]
fn reduced_motion_finishes_at_once() {
	let mut app = observing(
		".item{animation:fade 200ms 50ms 3 forwards}",
		"['prop',1,'data-ruvo-motion-end',5]",
		"[['prop',2,'style','color:red']]",
	);

	app.advance(100.0);
	assert!(app.record.borrow().logs.is_empty());
	app.engine.handle(Event::Viewport(Viewport {
		reduced_motion: true,
		..Viewport::new(400.0, 300.0, 1.0)
	}));
	app.engine.frame();
	next(&mut app);
	app.advance(1000.0);
	assert_eq!(
		app.record.borrow().logs,
		["2/animationend/fade/0.6/", "1/motionend/5"]
	);
}

/// `style` 属性の `transition` でも `var()` が使え、指定のない変数は代わりの値になる。
/// 指で戻した画面の動きを、アプリの CSS の変数で変えるために使う。
#[test]
fn inline_transitions_read_variables() {
	let moved = "transform:translateX(100px);transition:transform var(--slow,200ms) \
		var(--curve,cubic-bezier(0,0,1,1)) var(--late,0ms)";

	for (css, length) in [(".item{--slow:400ms;--late:100ms}", 500.0), ("", 200.0)] {
		let mut app = observing(
			css,
			"['prop',2,'style','transform:translateX(0px)']",
			&format!("[['prop',2,'style','{moved}']]"),
		);

		next(&mut app);
		app.advance(length - 1.0);
		assert!(app.record.borrow().logs.is_empty(), "{css}");
		app.advance(1.0);
		assert!(
			app.record.borrow().logs[0].starts_with("2/transitionend/transform/"),
			"{css}"
		);
	}
}
