// スクロール位置の往復を物理画素に丸める DOM の代役で確かめる。ブラウザは起動しない。
import assert from "node:assert/strict";
import { test } from "node:test";
import { NativeScroll } from "../../web/native-scroll.js";
import { watchPointer } from "../../web/pointer-input.js";

const PAGE = { x: 8, y: 16, width: 128, view: 80, height: 880, top: 0, margin: 40 };
const SCALES = [1, 1.25, 1.5, 2, 2.5, 2.625, 3];

/** 指定した位置の丸めと、利用者による移動だけを扱う。 */
class Element extends EventTarget {
	style = {};
	position = 0;
	writes = 0;

	/** 子の配置は不要。 */
	append() {}

	/** ブラウザが保持する実際の位置を返す。 */
	get scrollTop() {
		return this.position;
	}

	/** アプリによる位置指定を数え、描画倍率で位置を丸める。 */
	set scrollTop(value) {
		const scale = window.devicePixelRatio;

		this.position = Math.round(value * scale) / scale;
		this.writes++;
	}

	/** 利用者の移動や、位置指定後に届く通知を再現する。 */
	move(value) {
		this.position = value;
		this.dispatchEvent(new Event("scroll"));
	}
}

/** 倍率の切り替えと、Wasm が受け取る位置を記録できるようにする。 */
function setup(t) {
	const environment = {
		window: { devicePixelRatio: 1 },
		document: { createElement: () => new Element() },
		WheelEvent: { DOM_DELTA_PIXEL: 0, DOM_DELTA_LINE: 1, DOM_DELTA_PAGE: 2 },
	};

	for (const [key, value] of Object.entries(environment)) {
		const previous = Object.getOwnPropertyDescriptor(globalThis, key);

		Object.defineProperty(globalThis, key, { configurable: true, value });
		t.after(() => {
			if (previous) {
				Object.defineProperty(globalThis, key, previous);
			} else {
				delete globalThis[key];
			}
		});
	}

	const page = new NativeScroll(new Element());
	const moves = [];
	const events = new AbortController();

	page.watch((top) => moves.push(top), events.signal);
	t.after(() => events.abort());
	return { page, moves };
}

test("ホイールはページ単位の時だけ枠を測り、内側の要素が受け持つ時だけ標準動作を止める", (t) => {
	const { page } = setup(t);
	const sizes = [];
	const inputs = [];
	const origin = { getBoundingClientRect: () => ({ left: 3, top: 5 }) };
	const controller = new AbortController();

	/** 寸法の参照回数と、横と縦の取り違えを確かめる。 */
	function dimension(name, value) {
		Object.defineProperty(page.root, name, {
			get() {
				sizes.push(name);
				return value;
			},
		});
	}

	dimension("clientWidth", 192);
	dimension("clientHeight", 320);
	watchPointer(page.root, {
		/** 内側で受け持つ操作を横方向に限定して両方の経路を試す。 */
		onWheel(input) {
			inputs.push(input);
			return input.deltaX !== 0;
		},
	}, controller.signal, origin);
	t.after(() => controller.abort());

	/** 実際のホイールと同じ単位と表示領域内の座標を渡す。 */
	function wheel(deltaMode, deltaX, deltaY, ctrlKey = false) {
		const event = new Event("wheel", { cancelable: true });

		Object.assign(event, { clientX: 10, clientY: 13, deltaX, deltaY, deltaMode, ctrlKey });
		page.root.dispatchEvent(event);
		return event.defaultPrevented;
	}

	assert.equal(wheel(WheelEvent.DOM_DELTA_PIXEL, 0, 2.5), false);
	assert.equal(wheel(WheelEvent.DOM_DELTA_LINE, -1, 2), true);
	assert.equal(wheel(WheelEvent.DOM_DELTA_PAGE, 0, 1, true), false);
	assert.deepEqual(sizes, []);
	assert.equal(wheel(WheelEvent.DOM_DELTA_PAGE, 0.5, -1), true);
	assert.deepEqual(sizes, ["clientWidth", "clientHeight"]);
	assert.deepEqual(inputs, [
		{ x: 7, y: 8, deltaX: 0, deltaY: 2.5 },
		{ x: 7, y: 8, deltaX: -16, deltaY: 32 },
		{ x: 7, y: 8, deltaX: 96, deltaY: -320 },
	]);
});

/** Canvas 内の余白を除いた先頭が、枠の先頭に置かれているか。 */
function checkOrigin(page) {
	const top = parseFloat(page.canvas.style.top) + PAGE.margin - page.root.scrollTop;

	assert.ok(Math.abs(top * window.devicePixelRatio) < 0.0001, String(top));
}

test("各倍率で利用者が物理 1 画素ずつ往復すると、移動が届き、描画時に位置を書き戻さない", (t) => {
	const { page, moves } = setup(t);

	for (const scale of SCALES) {
		window.devicePixelRatio = scale;
		page.layout(PAGE);

		const writes = page.root.writes;

		for (const step of [1, 2, 1, 0]) {
			const top = step / scale;

			page.root.move(top);
			assert.deepEqual(moves.splice(0), [top]);
			page.layout({ ...PAGE, top: Math.fround(top) });
			checkOrigin(page);
		}

		assert.equal(page.root.writes, writes);
	}
});

test("アプリが物理 1 画素ずつ往復させても、同じ位置の通知を再送しない", (t) => {
	const { page, moves } = setup(t);

	for (const scale of SCALES) {
		window.devicePixelRatio = scale;
		page.layout(PAGE);

		for (const step of [1, 2, 1, 0]) {
			page.layout({ ...PAGE, top: Math.fround(step / scale) });
			assert.equal(page.root.scrollTop, step / scale);
			page.root.move(page.root.scrollTop);
			checkOrigin(page);
		}
	}

	assert.deepEqual(moves, []);
});

test("倍率が変わったら、以前の倍率で端数になっていた位置を設定し直す", (t) => {
	const { page, moves } = setup(t);
	const next = { ...PAGE, top: Math.fround(1 / 3) };

	page.layout(next);
	assert.equal(page.root.scrollTop, 0);
	checkOrigin(page);
	window.devicePixelRatio = 3;
	page.layout(next);
	assert.equal(page.root.scrollTop, 1 / 3);
	checkOrigin(page);
	page.root.move(page.root.scrollTop);
	assert.deepEqual(moves, []);
});

test("短い移動でも丸めた結果が隣の画素に変わったら、アプリの指定を反映する", (t) => {
	const { page, moves } = setup(t);

	for (const scale of SCALES) {
		window.devicePixelRatio = scale;

		for (const offset of [0.49, 0.51, 0.49, 0.5, 0, 1.49, 1.51, 1.49]) {
			const top = Math.fround(offset / scale);

			page.layout({ ...PAGE, top });
			assert.equal(page.root.scrollTop, Math.round(top * scale) / scale);
			page.root.move(page.root.scrollTop);
			checkOrigin(page);
		}
	}

	assert.deepEqual(moves, []);
});

test("ちょうど半画素の位置が Wasm でわずかに小さくなっても、慣性を止めない", (t) => {
	const { page, moves } = setup(t);

	window.devicePixelRatio = 2.5;
	page.layout(PAGE);

	const writes = page.root.writes;

	page.root.move(1.4);
	page.layout({ ...PAGE, top: Math.fround(1.4) });
	assert.equal(page.root.writes, writes);
	assert.deepEqual(moves, [1.4]);
	checkOrigin(page);
});
