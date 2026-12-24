/** `@supports` と `@container` を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /></View>';
const base = ".a, .b { width: 100px; height: 50px; background: red }";

check("条件のルール", (draw) => {
	const supported = draw(items, `
		${base}
		@supports (display: grid) and (not (display: table)) { .a { background: blue } }
		@supports (display: table) or selector(::before) { .b { background: blue } }
	`);

	supported.box("blue", [0, 0, 100, 50]);
	supported.box("red", [0, 50, 100, 50]);

	const nested = '<View class="root"><View class="wide"><View class="a" /></View>'
		+ '<View class="narrow"><View class="a" /></View></View>';
	const queried = draw(nested, `
		.wide, .narrow { container: card / inline-size; width: 400px }
		.narrow { width: 200px }
		.a { width: 100px; height: 50px; background: red }
		@container card (min-width: 300px) { .a { background: blue } }
	`);

	queried.box("blue", [0, 0, 100, 50]);
	queried.box("red", [0, 50, 100, 50]);
});
