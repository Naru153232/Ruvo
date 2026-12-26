// `Input` の属性のうち、SDK が変換するものを確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { diffProps } from "ruvo/props";

test("selection は開始と終了の文字列で送る", () => {
	const pass = { ops: [] as unknown[] };

	diffProps(pass as never, 1, {}, { selection: { start: 2 } });
	diffProps(pass as never, 1, {}, { selection: { start: 1, end: 3 } });

	assert.deepEqual(pass.ops, [["prop", 1, "selection", "2,2"], ["prop", 1, "selection", "1,3"]]);
});
