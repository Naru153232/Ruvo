/** `direction: rtl` の左右反転を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="row"><View class="a" /><View class="b" /></View><View class="c" /></View>';

check("右から左の配置", (draw) => {
	const page = draw(items, `
		.root { direction: rtl; width: 300px }
		.row { display: flex; height: 40px }
		.a { width: 100px; margin-inline-start: 20px; background: red }
		.b { width: 50px; background: blue }
		.c { width: 100px; height: 20px; background: red }
	`);

	page.box("red", [180, 0, 100, 40]);
	page.box("blue", [130, 0, 50, 40]);
	page.box("red", [200, 40, 100, 20]);
});
