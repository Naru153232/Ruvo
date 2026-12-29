/** 属性の部分一致と、`::before`、`::after` の箱を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" id="item-one" /><View class="b" /></View>';

check("属性と擬似要素", (draw) => {
	const page = draw(items, `
		.a, .b { width: 100px; height: 100px }
		.a[id^="item"][id$="ONE" i][id*="m-o"][id|="item"] { background: red }
		.b::before { content: ""; display: block; width: 50px; height: 50px; background: blue }
		.b::after { content: ""; display: block; width: 50px; height: 50px; background: lime }
	`);

	page.box("red", [0, 0, 100, 100]);
	page.box("blue", [0, 100, 50, 50]);
	page.box("lime", [0, 150, 50, 50]);
});
