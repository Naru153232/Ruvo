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
const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { ActionSheet, Alert, confirmDialog, FeedbackHost, promptDialog } =
	await import("ruvo/feedback");
const { ContextMenu } = await import("ruvo/context-menu");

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
