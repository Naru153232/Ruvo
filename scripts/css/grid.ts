/** Grid の列と行、名前付きの領域と線、省略形を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /></View>';
const paint = ".a { background: red } .b { background: blue }";

check("Grid", (draw) => {
	const areas = draw(items, `
		.root {
			display: grid; width: 400px; height: 300px;
			grid-template: "head head" 60px "side main" 1fr / 100px 1fr;
		}
		.a { grid-area: head } .b { grid-area: main } ${paint}
	`);

	areas.box("red", [0, 0, 400, 60]);
	areas.box("blue", [100, 60, 300, 240]);

	const lines = draw(items, `
		.root {
			display: grid; width: 400px; grid-auto-rows: 50px;
			grid-template-columns: [full-start] 50px [body-start] 1fr [body-end] 50px [full-end];
		}
		.a { grid-column: full } .b { grid-column: body-start / body-end } ${paint}
	`);

	lines.box("red", [0, 0, 400, 50]);
	lines.box("blue", [50, 50, 300, 50]);

	const repeated = draw(items, `
		.root {
			display: grid; width: 400px; grid-auto-rows: 50px;
			grid-template-columns: repeat(auto-fill, [cell] 100px);
		}
		.a { grid-column: cell 2 } .b { grid-area: 1 / cell 3 / auto / span 2 } ${paint}
	`);

	repeated.box("red", [100, 0, 100, 50]);
	repeated.box("blue", [200, 0, 200, 50]);

	const flow = draw(items, `
		.root { display: grid; width: 400px; grid: 80px / auto-flow 100px 50px } ${paint}
	`);

	flow.box("red", [0, 0, 100, 80]);
	flow.box("blue", [100, 0, 50, 80]);
});
