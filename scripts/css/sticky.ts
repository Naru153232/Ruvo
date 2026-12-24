/** `position: sticky` を検査する。スクロール前の位置は、端の指定まで下がる。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="list"><View class="a" /><View class="b" /></View></View>';

check("sticky の位置", (draw) => {
	const page = draw(items, `
		.list { height: 100px; overflow: hidden }
		.a { position: sticky; top: 10px; width: 100px; height: 20px; background: red }
		.b { width: 100px; height: 200px; background: blue }
	`);

	page.box("red", [0, 10, 100, 20]);
});
