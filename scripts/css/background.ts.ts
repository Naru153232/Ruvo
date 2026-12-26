/** 背景の画像の位置、大きさ、繰り返しと、重ね合わせを検査する。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /></View>';

check("背景の重ね合わせと位置", (draw) => {
	const page = draw(items, `
		.a {
			width: 100px;
			height: 100px;
			background:
				linear-gradient(red, red) no-repeat right 10px top 20px / 30px 40px,
				blue;
		}
		.b {
			width: 100px;
			height: 100px;
			background: linear-gradient(red, red) repeat-y 0 0 / 50px 10px, yellow;
		}
	`);

	page.box("red", [60, 20, 30, 40]);
	page.box("red", [0, 100, 50, 100]);
});
