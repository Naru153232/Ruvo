/** 色の関数、文字の単位、`accent-color` を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /><View class="c" /></View>';

check("色の関数と文字の単位", (draw) => {
	const page = draw(items, `
		.root { font-size: 20px; line-height: 30px; accent-color: red }
		.a { width: 10ch; height: 1lh; background: color-mix(in oklch, red 100%, blue 0%) }
		.b { width: 10ex; height: 10px; background: color(srgb 0 1 0) }
		.c { width: 1ic; height: 10px; background: rgb(from var(--ruvo-accent) r 255 b) }
	`);

	page.box("red", [0, 0, 100, 30]);
	page.box("lime", [0, 30, 100, 10]);
	page.box("yellow", [0, 40, 20, 10]);
});
