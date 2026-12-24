/** `display: inline-block` などの行の配置を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /><View class="c" /><View class="d" /></View>';

check("行に並ぶ箱", (draw) => {
	const page = draw(items, `
		.root { width: 300px }
		.a { display: inline-block; width: 100px; height: 40px; background: red }
		.b { display: inline-flex; width: 100px; height: 40px; background: blue }
		.c { width: 100px; height: 20px; background: red }
		.d { display: inline-grid; width: 100px; height: 40px; background: blue }
	`);

	page.box("red", [0, 0, 100, 40]);
	page.box("blue", [100, 0, 100, 40]);
	page.box("red", [0, 40, 100, 20]);
	page.box("blue", [0, 60, 100, 40]);
});
