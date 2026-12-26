/** `@layer` の順番と `revert-layer` を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /></View>';

check("層の順番", (draw) => {
	const page = draw(items, `
		@layer base, theme;
		.a, .b { width: 100px; height: 100px }
		@layer theme { .a { background: red } .b { background: revert-layer } }
		@layer base { .root .a { background: blue } .b { background: lime } }
	`);

	page.box("red", [0, 0, 100, 100]);
	page.box("lime", [0, 100, 100, 100]);
});
