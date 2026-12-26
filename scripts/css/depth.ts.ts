/** 奥行きのある変形の、遠近、描く順番、裏面を検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a"><View class="b" /><View class="c" /></View></View>';
const base = `
	.a { width: 100px; height: 100px; margin: 100px }
	.b, .c { position: absolute; left: 0; top: 0; width: 100px; height: 100px }
	.b { background: red }
	.c { background: blue }
`;

check("遠近と前後の順番", (draw) => {
	const near = draw(items, `${base}
		.a { perspective: 200px }
		.b { transform: translateZ(100px) }
		.c { display: none }
	`);

	near.box("red", [50, 50, 200, 200]);

	const sorted = draw(items, `${base}
		.a { transform-style: preserve-3d }
		.b { transform: translateZ(1px) }
	`);

	sorted.box("red", [100, 100, 100, 100]);
});

check("裏返したカード", (draw) => {
	const page = draw(items, `${base}
		.a { transform-style: preserve-3d; transform: rotateY(180deg) }
		.b, .c { backface-visibility: hidden }
		.c { transform: rotateY(180deg) }
	`);

	page.box("blue", [100, 100, 100, 100]);
});
