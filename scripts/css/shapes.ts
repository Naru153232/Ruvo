/** `conic-gradient()`、`border-style`、`clip-path`、`mask` を、色の境目の位置で検査する。 */
import assert from "node:assert/strict";

import { check, colors } from "./page.ts";

const item = '<View class="root"><View class="a" /></View>';

check("円すい形のグラデーション", (draw) => {
	const page = draw(item, `
		.a { width: 100px; height: 100px; background: conic-gradient(red 0 90deg, lime 0 50%, blue 0) }
	`);

	assert.deepEqual(page.at(75, 25), colors.red);
	assert.deepEqual(page.at(75, 75), colors.lime);
	assert.deepEqual(page.at(25, 50), colors.blue);
});

check("二重線と破線の枠線", (draw) => {
	const double = draw(item, ".a { width: 100px; height: 100px; border: 9px double red }");

	assert.deepEqual(double.at(50, 1), colors.red);
	assert.deepEqual(double.at(50, 4), colors.white);
	assert.deepEqual(double.at(50, 7), colors.red);

	const dashed = draw(item, ".a { width: 100px; height: 100px; border-top: 10px dashed red }");
	const row = Array.from({ length: 100 }, (_, x) => dashed.at(x, 5)[1]);

	assert.deepEqual(dashed.at(1, 5), colors.red);
	assert.deepEqual(dashed.at(98, 5), colors.red);
	assert.ok(row.includes(255), "破線の間に隙間がありません");
});

check("形の切り抜き", (draw) => {
	const inset = draw(item, ".a { width: 100px; height: 100px; background: blue; clip-path: inset(10px 20px) }");

	inset.box("blue", [20, 10, 60, 80]);

	const polygon = draw(item, `
		.a { width: 100px; height: 100px; background: blue; clip-path: polygon(0 0, 100% 0, 0 100%) }
	`);

	assert.deepEqual(polygon.at(20, 20), colors.blue);
	assert.deepEqual(polygon.at(80, 80), colors.white);
});

check("マスク", (draw) => {
	const page = draw(item, `
		.a {
			width: 100px; height: 100px; background: blue;
			mask: linear-gradient(black, black) 10px 20px / 30px 40px no-repeat;
		}
	`);

	page.box("blue", [10, 20, 30, 40]);
});
