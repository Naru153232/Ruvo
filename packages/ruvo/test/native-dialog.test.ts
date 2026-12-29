// 警告、操作の一覧、メニューが OS の表示を使い、ないときは Ruvo が描くことを確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
let requests: { id: number; request: any }[] = [];

/** OS の表示の依頼は取り出し、画面の変更だけを代役に渡す。 */
engine.commit = (ops: any[][]) => {
	requests.push(...ops.filter((op) => op[0] === "dialog").map((op) => ({ id: op[1], request: op[2] })));
	commit(ops.filter((op) => op[0] !== "dialog"));
};

/** 描き直しを待つ。 */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
const { render, state } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { ActionSheet, Alert, confirmDialog, FeedbackHost, promptDialog } =
	await import("ruvo/feedback");
const { ContextMenu } = await import("ruvo/context-menu");
const { openDialog } = await import("ruvo/native-dialog");

/** OS の表示の有無を切り替える。 */
function support(on: boolean): void {
	engine.hostInfo = { ...engine.hostInfo, dialogs: { alert: on, sheet: on, menu: on } };
}

/** 送った依頼を取り出す。 */
function sent(): { id: number; request: any }[] {
	const found = requests;

	requests = [];
	return found;
}

/** 利用者の答えを返す。 */
function reply(id: number, button: number | null, text = ""): void {
	host.emit(0, "dialog", { id, button, text });
}

test("確認は OS の警告を一つずつ開き、進むボタンだけ true を返す", async () => {
	support(true);
	const first = confirmDialog({ title: "消しますか", destructive: true, okLabel: "消す" });
	const second = promptDialog({ title: "名前", defaultValue: "a" });
	const [opened, ...rest] = sent();

	assert.equal(rest.length, 0);
	assert.equal(opened!.request.kind, "alert");
	assert.deepEqual(opened!.request.buttons.map((item: any) => item.role), ["cancel", "destructive"]);
	reply(opened!.id, 1);
	assert.equal(await first, true);

	const [next] = sent();

	assert.equal(next!.request.input.value, "a");
	reply(next!.id, 1, "太郎");
	assert.equal(await second, "太郎");
});

test("Alert と ActionSheet は、押したものの処理を呼ぶ", async () => {
	const calls: string[] = [];

	support(true);
	sent();
	Alert.alert("題名", "本文", [
		{ text: "やめる", style: "cancel" },
		{ text: "進む", onPress: () => calls.push("進む") },
	], { onDismiss: () => calls.push("閉じた") });
	reply(sent()[0]!.id, 1);

	const chosen = ActionSheet.show({
		actions: [{ label: "写す" }, { label: "消す", destructive: true, onPress: () => calls.push("消す") }],
		anchor: { x: 1, y: 2 },
	});
	const sheet = sent()[0]!;

	assert.deepEqual(sheet.request.at, [1, 2]);
	assert.equal(sheet.request.buttons.length, 3);
	reply(sheet.id, 1);
	assert.equal(await chosen, 1);

	const cancelled = ActionSheet.show({ actions: [{ label: "写す" }] });

	reply(sent()[0]!.id, 1);
	assert.equal(await cancelled, null);
	assert.deepEqual(calls, ["進む", "消す"]);
});

test("OS の表示がなければ FeedbackHost に描く", async () => {
	support(false);
	render(() => jsx(FeedbackHost, {}));
	sent();

	const chosen = ActionSheet.show({ title: "操作", actions: [{ label: "写す" }] });

	await settle();
	assert.equal(sent().length, 0);
	host.emit(host.find((node) => String(node.props.class).includes("ruvo-action ")
		|| node.props.class === "ruvo-action").id, "click", {});
	assert.equal(await chosen, 0);
});

test("ContextMenu は OS のメニューを開き、選んだ項目を呼ぶ", () => {
	const calls: string[] = [];

	support(true);
	render(() => jsx(ContextMenu, {
		items: [{ label: "写す", onPress: () => calls.push("写す") }],
		onClose: () => calls.push("閉じた"),
		class: "target",
		children: "x",
	}));
	host.emit(host.find((node) => node.props.class === "target").id, "contextmenu", { x: 5, y: 6 });

	const opened = sent()[0]!;

	assert.deepEqual(opened.request.at, [5, 6]);
	reply(opened.id, 0);
	assert.deepEqual(calls, ["閉じた", "写す"]);
});

test("OS のメニューは表示後に配列や項目が変わっても表示時の操作だけを呼ぶ", () => {
	const calls: string[] = [];
	const edit = { label: "名前変更", onPress: () => calls.push("名前変更") };
	const remove = { label: "削除", onPress: () => calls.push("削除"), destructive: true };
	const items = [edit, remove];
	const reversed = state(false);

	support(true);
	render(() => jsx(ContextMenu, { items: reversed.value ? [remove, edit] : items }));
	host.emit(host.root!.id, "contextmenu", { x: 5, y: 6 });

	const [opened] = sent();

	assert.equal(opened!.request.buttons[0].label, "名前変更");
	reversed.value = true;
	items.reverse();
	edit.onPress = remove.onPress;
	reply(opened!.id, 0);
	reply(opened!.id, 0);
	assert.deepEqual(calls, ["名前変更"]);
});

test("Ruvo のメニューは描画後に元の項目を書き換えても、行に表示した処理を呼ぶ", () => {
	const calls: unknown[] = [];
	const first = { label: "名前変更", onPress() { calls.push(this); } };
	const last = { label: "削除", onPress() { calls.push("削除"); } };

	support(true);
	render(jsx(ContextMenu, { native: false, items: [first, last] }));
	host.emit(host.root!.id, "contextmenu", { x: 5, y: 6 });
	const row = host.find((node) => node.tag === "button");

	assert.equal(row.children[0]!.text, "名前変更");
	first.label = last.label;
	first.onPress = last.onPress;
	host.emit(row.id, "click");
	assert.equal(calls.length, 1);
	assert.equal(calls[0], first);
	assert.equal(sent().length, 0);
	render(null);
});

test("メニューと警告と一覧は、表示したメソッドの this に渡された項目を使う", async () => {
	const calls: unknown[] = [];
	const item = { label: "名前変更", onPress() { calls.push(this); } };
	const button = { text: "次", onPress() { calls.push(this); } };

	/** メソッドが自身の列挙可能なプロパティに含まれない項目。 */
	class Action {
		label = "実行";

		/** このインスタンスが操作を受け取ったことを記録する。 */
		onPress(): void {
			calls.push(this);
		}
	}

	const action = new Action();

	support(true);
	render(jsx(ContextMenu, { items: [item] }));
	host.emit(host.root!.id, "contextmenu", { x: 5, y: 6 });
	reply(sent()[0]!.id, 0);
	Alert.alert("確認", "", [button]);
	button.onPress = () => { calls.push("変更後"); };
	reply(sent()[0]!.id, 0);
	const chosen = ActionSheet.show({ actions: [action] });

	action.onPress = () => { calls.push("変更後"); };
	reply(sent()[0]!.id, 0);
	assert.equal(await chosen, 0);
	assert.equal(calls.length, 3);
	assert.equal(calls[0], item);
	assert.equal(calls[1], button);
	assert.equal(calls[2], action);
});

test("OS の文字数上限は UTF-8 で判定し、上限を超えた警告の後も次を開く", async () => {
	support(true);
	const limit = "あ".repeat(5461) + "a";
	const first = confirmDialog({ title: "上限", message: limit });
	const second = confirmDialog({ title: "超過", message: limit + "a" });
	const third = promptDialog({ title: "入力", defaultValue: "\ud800" });
	const last = confirmDialog({ title: "次" });
	const [valid] = sent();

	assert.equal(valid!.request.message, limit);
	reply(valid!.id, 1);
	assert.deepEqual(await Promise.all([first, second, third]), [true, false, null]);

	const [next, ...rest] = sent();

	assert.equal(next!.request.title, "次");
	assert.equal(rest.length, 0);
	reply(next!.id, null);
	assert.equal(await last, false);
});

test("OS のボタン数の上限にはやめるボタンも含め、送らなかった一覧を一度だけ中止する", async () => {
	support(true);
	const actions = Array.from({ length: 256 }, (_, i) => ({ label: String(i) }));
	const cancelled: string[] = [];
	const first = ActionSheet.show({ actions, onCancel: () => cancelled.push("中止") });
	const next = ActionSheet.show({ actions: actions.slice(1) });

	assert.equal(sent().length, 0);
	assert.equal(await first, null);
	assert.deepEqual(cancelled, ["中止"]);

	const [opened] = sent();

	assert.equal(opened!.request.buttons.length, 256);
	reply(opened!.id, 254);
	assert.equal(await next, 254);
});

test("ホストが知らせた上限を各文字列に適用し、閉じた依頼への中止は返さない", async () => {
	support(true);
	Object.assign(engine.hostInfo.dialogs, { maxTextBytes: 3, maxButtons: 1 });
	const request = { kind: "alert" as const, buttons: [{ label: "OK" }] };
	const cancelled: unknown[] = [];

	for (const invalid of [
		{ title: "長文" }, { buttons: [{ label: "長文" }] }, { input: { placeholder: "長文" } },
		{ buttons: [{ label: "a" }, { label: "b" }] }, { buttons: [] },
	]) {
		openDialog({ ...request, ...invalid }, ({ button }) => cancelled.push(button));
	}

	const close = openDialog({ ...request, title: "長文" }, () => cancelled.push("遅延"));

	close();
	await Promise.resolve();
	assert.deepEqual(cancelled, [null, null, null, null, null]);
	assert.equal(sent().length, 0);
	support(true);
});

test("警告から開いた警告は一度だけ送信し、応答処理が例外でも次へ進む", () => {
	support(true);
	Alert.alert("A", undefined, [{
		onPress: () => {
			Alert.alert("B");
			throw new Error("処理の失敗");
		},
	}]);
	const [first] = sent();

	assert.throws(() => reply(first!.id, 0), /処理の失敗/);
	const [next, ...rest] = sent();

	assert.equal(next!.request.title, "B");
	assert.equal(rest.length, 0);
	reply(first!.id, 0);
	reply(next!.id, 0);
	assert.equal(sent().length, 0);
});

test("一覧の選択や中止の処理が例外なら Promise を拒否し、次へ進む", async () => {
	support(true);
	/** 利用者が指定した処理での失敗。 */
	function fail(): never {
		throw new Error("操作の失敗");
	}

	const first = ActionSheet.show({ actions: [{ label: "失敗", onPress: fail }] });
	const second = ActionSheet.show({ actions: [], onCancel: fail });
	const last = confirmDialog({ title: "次" });

	reply(sent()[0]!.id, 0);
	await assert.rejects(first, /操作の失敗/);
	reply(sent()[0]!.id, null);
	await assert.rejects(second, /操作の失敗/);
	reply(sent()[0]!.id, 1);
	assert.equal(await last, true);
});
