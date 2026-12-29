// カスタム要素を作り直さず、指定を外したプロパティだけを元に戻すことを確かめる。

import assert from "node:assert/strict";
import { test } from "node:test";
import { Elements } from "../../web/elements.js";

/** 既定の値を持つカスタム要素と、その表示先の代役。 */
class Element extends EventTarget {
	style = {};
	value = 10;
	#disabled = false;

	/** 継承した getter から状態を読む。 */
	get disabled() { return this.#disabled; }

	/** 書き込みを自身のプロパティにせず、内部で持つ。 */
	set disabled(value) { this.#disabled = value; }

	/** 表示は行わない。 */
	append() {}

	/** 描画面への挿入は行わない。 */
	after() {}
}

test("削除した指定は初期値に戻し、追加したプロパティは消す", (t) => {
	globalThis.document = { createElement: () => new Element(), getElementById: () => new Element() };
	t.after(() => delete globalThis.document);
	const elements = new Elements();

	/** フレームの位置は固定し、SDK の渡すプロパティだけを変える。 */
	const update = (props) => {
		const data = JSON.stringify({ instance: 1, events: [], props });
		const area = "0 0 20 20";

		elements.update(["1", "web:my-rating", 1, area, area, data].join("\t"));
		return elements.shown.get("1").element;
	};

	const first = update({ value: 1, disabled: true, extra: "hello" });

	assert.equal(first.disabled, true);
	assert.equal(first.extra, "hello");
	assert.equal(update({ value: 2 }), first);
	assert.equal(first.disabled, false);
	assert.equal(first.value, 2);
	assert.equal("extra" in first, false);
	assert.equal(update({}).value, 10);
	assert.equal(elements.shown.get("1").defaults.size, 0);
});
