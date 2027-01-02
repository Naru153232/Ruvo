//! 通知の許可確認、遅延、拒否、中止と不正な投稿を本物の JS エンジンで検査する。

mod common;

use common::{App, module};
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{JsEngine, NotificationAction, NotificationOutcome};

/// OS の返事を保留したまま画面を操作し、別の依頼の完了や二重投稿がないかを確かめる。
fn notifications(js: impl JsEngine) {
	let dir = tempfile::tempdir().unwrap();
	let source = r#"
		import { Button, state } from "ruvo";
		import { Permissions, Notifications } from "ruvo/notifications";
		const status = state("確認中");
		const query = Permissions.query("notifications");
		query.then(
			value => { status.value = value; },
			error => { status.value = error.code; },
		);
		/** 最初の押下で照会を中止し、許可をもらった次の押下で投稿する。 */
		async function act() {
			if (status.value === "確認中") {
				query.cancel();
				status.value = await Permissions.request("notifications");
			} else {
				status.value = await Notifications.show({ title: "朝🌸", body: "おはよう\n桜の丘" })
					.then(() => "受付", error => error.code);
			}
		}
		/** 両方の機能がある場合にだけ表示する。 */
		export default function App() {
			if (!Permissions.isAvailable("notifications") || !Notifications.isAvailable()) return null;
			return <Button onPress={act}>{status.value}</Button>;
		}
	"#;

	std::fs::write(dir.path().join("App.tsx"), source).unwrap();
	let update = Compiler::new(dir.path(), "App.tsx").build_all().unwrap();
	let mut app = App::from_js(js);

	app.engine.apply_update(update.into_update(1));
	assert_eq!(app.texts(), ["確認中"]);
	let first = app.record.borrow_mut().notifications.pop().unwrap();

	assert_eq!(first.action, NotificationAction::Query);
	assert!(first.owner.upgrade().is_some());
	assert!(app.key("Tab"));
	assert!(app.key("Enter"));
	assert_eq!(app.texts(), ["cancelled"]);
	assert_eq!(app.record.borrow().cancelled_notifications, [first.token]);
	assert!(first.owner.upgrade().is_none());
	let permission = app.record.borrow_mut().notifications.pop().unwrap();

	assert_ne!(first.token, permission.token);
	assert_eq!(permission.action, NotificationAction::Request);
	app.engine
		.complete_notification(first.token, Ok(NotificationOutcome::Denied));
	assert_eq!(app.texts(), ["cancelled"]);
	app.engine
		.complete_notification(permission.token, Ok(NotificationOutcome::Granted));
	assert_eq!(app.texts(), ["granted"]);

	for (result, label) in [
		(NotificationOutcome::Denied, "denied"),
		(NotificationOutcome::Posted, "受付"),
	] {
		assert!(app.key("Enter"));
		let post = app.record.borrow_mut().notifications.pop().unwrap();

		assert_eq!(
			post.action,
			NotificationAction::Show {
				title: "朝🌸".into(),
				body: "おはよう\n桜の丘".into(),
			}
		);
		app.engine.complete_notification(post.token, Ok(result));
		app.engine
			.complete_notification(post.token, Ok(NotificationOutcome::Denied));
		assert_eq!(app.texts(), [label]);
	}

	assert!(app.record.borrow().notifications.is_empty());
	assert!(app.record.borrow().logs.is_empty());
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// Android と同じ QuickJS で確認する。
#[test]
fn notifications_quickjs() {
	notifications(QuickJsEngine::new().unwrap());
}

/// Apple ホストの JavaScriptCore で同じ操作を確認する。
#[cfg(target_vendor = "apple")]
#[test]
fn notifications_javascriptcore() {
	notifications(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// サンプルの照会が二度失敗しても申請はせず、手動で再確認した結果だけを採用する。
fn retry(js: impl JsEngine) {
	use ruvo_platform::{DeviceError, Event, Viewport};
	let dir = tempfile::tempdir().unwrap();

	for (name, source) in [
		(
			"App.tsx",
			include_str!("../../../examples/notifications/src/App.tsx"),
		),
		(
			"App.css",
			include_str!("../../../examples/notifications/src/App.css"),
		),
	] {
		std::fs::write(dir.path().join(name), source).unwrap();
	}

	let update = Compiler::new(dir.path(), "App.tsx").build_all().unwrap();
	let mut app = App::from_js(js);

	app.engine
		.handle(Event::Viewport(Viewport::new(390.0, 844.0, 2.0)));
	app.engine.apply_update(update.into_update(1));

	for note in [
		"処理できませんでした。再確認してください",
		"通知の設定を取得できません。少し待って再確認してください",
	] {
		let query = app.record.borrow_mut().notifications.pop().unwrap();

		assert_eq!(query.action, NotificationAction::Query);
		app.engine
			.complete_notification(query.token, Err(DeviceError::Io));
		app.engine.frame();
		let nodes = app.engine.semantics();

		assert!(nodes.iter().any(|node| node.label == "未確認"));
		assert!(nodes.iter().any(|node| node.label == note));
		assert!(
			!nodes
				.iter()
				.any(|node| matches!(node.label.as_str(), "通知の許可を求める" | "通知を送る"))
		);
		let retry = nodes
			.iter()
			.find(|node| node.label == "設定を再確認")
			.unwrap()
			.id;

		assert!(app.engine.accessibility_activate(retry));
		app.engine
			.complete_notification(query.token, Ok(NotificationOutcome::Granted));
		assert!(!app.texts().iter().any(|text| text == "オン"));
	}

	let query = app.record.borrow_mut().notifications.pop().unwrap();

	assert_eq!(query.action, NotificationAction::Query);
	app.engine
		.complete_notification(query.token, Ok(NotificationOutcome::Prompt));
	assert!(app.texts().iter().any(|text| text == "未設定"));
	assert!(app.texts().iter().any(|text| text == "通知の許可を求める"));
	assert!(app.record.borrow().notifications.is_empty());
	assert!(app.errors().is_empty(), "{:?}", app.errors());
}

/// Android と同じ処理系で手動再照会を確認する。
#[test]
fn retry_quickjs() {
	retry(QuickJsEngine::new().unwrap());
}

/// Apple と同じ処理系でも遅れて届いた応答を無視する。
#[cfg(target_vendor = "apple")]
#[test]
fn retry_javascriptcore() {
	retry(ruvo_js_jsc::JscEngine::new().unwrap());
}

/// SDK を経由しない命令で、起動時、重複、タイマーからの投稿を拒否する。
#[test]
fn rejects_invalid_commands() {
	let mut app = App::new();
	let raw = r#"
		const { commit, onEvent } = globalThis.__ruvo;
		globalThis.__ruvo.deviceResult = m => console.log(m.error ?? m.value);
		commit([["create",1,"button"],["text",2,"実行"],["insert",1,2,null],["root",1],
			["notification",1,"request"],["notification",2,"show","起動",""],
			["notification",3,"show","改\n行",""],["notification",4,"show","あ".repeat(86),""],
			["notification",5,"show","題","\0"],["notification",6,"query",false],
			["notification",7,"query"],["notification",8,"query"]]);
		onEvent((id, type) => {
			if (type !== "click") return;
			commit([["notification",9,"show","秘密","本文"],["notification",10,"request"]]);
			setTimeout(() => commit([["notification",11,"show","タイマー",""]]), 5);
		});
	"#;

	app.update(vec![module("src/App.tsx", raw)], "");
	let query = app.record.borrow_mut().notifications.pop().unwrap();

	assert_eq!(query.action, NotificationAction::Query);
	app.engine
		.complete_notification(query.token, Ok(NotificationOutcome::Posted));
	assert!(app.engine.accessibility_activate(1));
	let post = app.record.borrow_mut().notifications.pop().unwrap();

	app.engine
		.complete_notification(post.token, Ok(NotificationOutcome::Prompt));
	app.advance(50.0);
	assert!(app.record.borrow().notifications.is_empty());
	assert_eq!(
		app.record.borrow().logs,
		[
			"denied",
			"denied",
			"invalid",
			"too_large",
			"invalid",
			"invalid",
			"busy",
			"io",
			"denied",
			"io",
			"denied"
		]
	);
	assert!(app.errors().is_empty());
}

/// SDK を経由しなくても、起動時に即時投稿や権限の要求はできない。未来の予約は許可を調べるホストに渡す。
#[test]
fn only_identified_future_notices_can_be_scheduled_without_a_gesture() {
	let mut app = App::new();
	let raw = r#"
		const { commit } = globalThis.__ruvo;
		globalThis.__ruvo.deviceResult = m => console.log(m.error ?? m.value);
		const item = { id:"lecture", title:"講義", at:Date.now()+60000 };
		commit([["create",1,"view"],["root",1],
			["notification",1,"requestSound"],
			["notification",2,"schedule",{...item, at:0},true],
			["notification",3,"schedule",{...item, id:null},true],
			["notification",4,"schedule",item,true]]);
	"#;

	app.update(vec![module("src/App.tsx", raw)], "");
	let job = app.record.borrow_mut().notifications.pop().unwrap();

	assert!(matches!(job.action, NotificationAction::Schedule(_, true)));
	app.engine
		.complete_notification(job.token, Ok(NotificationOutcome::Denied));
	assert_eq!(
		app.record.borrow().logs,
		["denied", "invalid", "invalid", "denied"]
	);
}
