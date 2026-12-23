/** 固定の末端の再利用と、通常の評価に戻す必要のある境界を検査する。 */
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { Instance } from "velix/runtime";

const host = installMockHost();
const { render, state, Text, View, Button, Input, useEffect } = await import("velix");
const { runtime } = await import("velix/runtime");
const { jsx } = await import("velix/jsx-runtime");

/** 一つのホスト要素を根とするテスト画面の子を取得する。 */
function children(): Instance[] {
	assert(runtime.tree?.kind === "host");
	return runtime.tree.children;
}

test("同じ見出しと空要素を再利用し、新しい数値だけを送る", () => {
	/** 呼び出すたびに JSX の要素を新しく作る。 */
	function screen(value: number) {
		return jsx(View, { children: [
			jsx(Text, { className: "heading", children: "海岸" }, "heading"),
			jsx(View, { "aria-hidden": true }, "line"),
			jsx(Text, { children: value }, "counter"),
		] });
	}
	render(screen(1));
	const previous = children();

	host.batches.length = 0;
	render(screen(2));
	assert.equal(children()[0], previous[0]);
	assert.equal(children()[1], previous[1]);
	assert.notEqual(children()[2], previous[2]);
	assert.equal(host.batches.length, 1);
	assert.equal(host.batches[0].length, 1);
	assert.equal(host.batches[0][0][0], "setText");
	assert.equal(host.batches[0][0][2], "2");
});

test("キーを動かしたときは同じ要素を使い、属性の変更や削除は反映する", () => {
	const title = jsx(Text, { className: "large", children: "夏" }, 1);
	const other = jsx(Text, { children: "秋" }, "1");

	render(jsx(View, { children: [title, other] }));
	const previous = children();

	render(jsx(View, { children: [other, title] }));
	assert.equal(children()[0], previous[1]);
	assert.equal(children()[1], previous[0]);
	render(jsx(View, { children: [other, jsx(Text, { "aria-label": "春", children: "夏" }, 1)] }));
	assert.match(host.dump(), /aria-label=春/);
	assert.doesNotMatch(host.dump(), /large/);
	assert.throws(() => render(jsx(View, { children: [title, title] })), /重複/);
});

test("コールバック、制御された入力、動的な属性を再評価する", () => {
	const history: string[] = [];

	/** 同じ文言でも押下時の動作は新しいものを使う。 */
	function screen(label: string) {
		return jsx(View, { children: [
			jsx(Button, { children: "実行", onPress: () => history.push(label) }),
			jsx(Input, { value: "固定", onInput: () => {} }),
			jsx(Text, {
				/** 通常の評価で毎回読み直す。 */
				get className() { return label; },
				children: "日付",
			}),
		] });
	}
	render(screen("前"));
	const previous = children();

	render(screen("後"));
	assert(children().every((node, i) => node !== previous[i]));
	host.emit(host.find(n => n.tag === "button").id, "click");
	assert.deepEqual(history, ["後"]);
	assert.match(host.dump(), /class=後/);
	const input = host.find(n => n.tag === "input");

	input.props.value = "編集";
	host.emit(input.id, "input", { value: "編集" });
	assert.equal(input.props.value, "固定");
});

test("子の購読を保ち、文字との置換時に一度だけ解除する", () => {
	const value = state("月");
	let disposed = 0;

	/** 同じ要素を渡したままでも、状態の読み直しは毎回必要になる。 */
	function Label() {
		useEffect(() => () => { disposed++; }, []);
		return jsx(Text, { children: value.value });
	}
	const node = jsx(View, { children: jsx(Label, {}) });

	render(node);
	value.value = "星";
	assert.match(host.dump(), /星/);
	render(jsx(View, { children: "太陽" }));
	assert.equal(disposed, 1);
	assert.equal(host.dump(), '<view>"太陽"</view>');
});

test("列挙されない子も以前の空要素のままにしない", () => {
	render(jsx(Text, {}));
	const props = Object.defineProperty({}, "children", { value: "夕映え" });

	render(jsx(Text, props));
	assert.equal(host.dump(), '<text>"夕映え"</text>');
	render(jsx(Text, {}));
	assert.equal(host.dump(), "<text></text>");
});

test("同じ描画で属性と子を一度だけ読み、次の差分を表示中の値から求める", () => {
	let labels = 0;
	let lines = 0;

	render(jsx(Text, {
		/** 参照回数によって変わる文章を返す。 */
		get children() { return ++lines === 1 ? "朝" : "夜"; },
		/** 初回以降の値が違う属性も子と同じように扱う。 */
		get title() { return ++labels === 1 ? "一日" : "二日"; },
	}));
	assert.match(host.dump(), /一日/);
	assert.match(host.dump(), /朝/);
	assert.deepEqual([labels, lines], [1, 1]);
	render(jsx(Text, { title: "二日", children: "夜" }));
	assert.match(host.dump(), /二日/);
	assert.match(host.dump(), /夜/);
});
