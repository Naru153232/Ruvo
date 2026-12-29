/** `float` と `clear` の回り込みと、Grid の `subgrid` を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /></View>';
const paint = ".a { background: red } .b { background: blue }";

check("float", (draw) => {
	const beside = draw(items, `
		.root { display: flow-root; width: 400px }
		.a { float: left; width: 100px; height: 60px }
		.b { height: 40px; overflow: hidden } ${paint}
	`);

	beside.box("red", [0, 0, 100, 60]);
	beside.box("blue", [100, 0, 300, 40]);

	const cleared = draw(items, `
		.root { display: block; width: 400px }
		.a { float: right; width: 100px; height: 60px }
		.b { clear: both; height: 40px } ${paint}
	`);

	cleared.box("red", [300, 0, 100, 60]);
	cleared.box("blue", [0, 60, 400, 40]);
});

check("subgrid", (draw) => {
	const nested = '<View class="root"><View class="sub"><View class="a" /><View class="b" /></View></View>';
	const columns = draw(nested, `
		.root { display: grid; width: 400px; column-gap: 20px; grid-template-columns: auto 1fr }
		.sub { display: grid; grid-column: span 2; padding: 0 10px; grid-template-columns: subgrid }
		.a { width: 100px; height: 50px } .b { height: 50px } ${paint}
	`);

	columns.box("red", [10, 0, 100, 50]);
	columns.box("blue", [130, 0, 260, 50]);
});
