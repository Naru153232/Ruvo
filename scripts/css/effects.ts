/** `radial-gradient()` と `filter` を検査する。色の行列は Web だけが描くため、位置は変わらないことを確かめる。 */
import { check } from "./page.ts";

const items = '<View class="root"><View class="a" /><View class="b" /></View>';

check("効果と円形グラデーション", (draw) => {
	const page = draw(items, `
		.a { width: 100px; height: 100px; background: radial-gradient(circle closest-side, red 100%, blue 100%) }
		.b { width: 100px; height: 100px; background: blue; filter: brightness(1) }
	`);

	page.box("blue", [0, 100, 100, 100]);
});
