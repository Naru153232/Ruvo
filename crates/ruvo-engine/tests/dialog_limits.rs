//! SDK の版にかかわらず、受理できない依頼にも一度だけ中止応答を返す。
mod common;
use common::{App, module};

/// JS 側が送信前検査を持たない場合にも、拒否を通知し次の要求を処理できる。
#[test]
fn invalid_dialog_completes_without_starting_another_gesture() {
	let source = r#"
		const {commit, onEvent, hostInfo} = globalThis.__ruvo;
		const {maxTextBytes, maxButtons} = hostInfo.dialogs;
		console.log(maxTextBytes, maxButtons);
		onEvent((_, type, data) => {
			if (type === "dialog") {
				console.log("cancel", data.id, data.button === null, data.text === "");
			}
		});
		commit([
			["dialog", 1, {kind:"alert", buttons:[{label:"OK"}], message:"あ".repeat(5500)}],
			["dialog", 2, {kind:"menu", buttons:[]}],
			["dialog", 3, null],
			["dialog", 4, {kind:"sheet", buttons:Array(257).fill({label:"選択"})}]
		]);
	"#;
	let mut app = App::new();

	app.update(vec![module("src/App.tsx", source)], "");
	assert!(app.errors().is_empty(), "{:?}", app.errors());
	assert_eq!(
		app.record.borrow().logs,
		[
			"16384 256",
			"cancel 1 true true",
			"cancel 2 true true",
			"cancel 4 true true"
		]
	);
}
