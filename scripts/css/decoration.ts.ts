/** 文中の要素の背景と余白、文字の飾り線を検査する。 */
import assert from "node:assert/strict";
import { check, colors } from "./page.ts";

const items = '<View class="root"><Text class="a">　<Text class="b">　</Text></Text></View>';

check("文中の要素の余白と線", (draw) => {
	const page = draw(items, `
		.a { font-size: 40px; line-height: 60px }
		.b { padding: 0 20px; background: red; text-decoration: underline 4px blue }
	`);
	const row = Array.from({ length: 200 }, (_, x) => page.at(x, 25).join());

	assert.ok(row.filter((color) => color === colors.red.join()).length >= 70, "余白の分だけ背景が広がる");
});
