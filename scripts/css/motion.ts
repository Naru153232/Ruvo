/** `transition-*`、`animation-*` と、`translate`、`rotate`、`scale` の個別指定を検査する。 */
import { check } from "./page.ts";

const box = '<View class="root"><View class="a" /></View>';
const base = ".root { width: 400px; height: 300px } .a { width: 100px; height: 100px; background: red }";

check("動きの個別指定", (draw) => {
	const moved = draw(box, `${base} .a { translate: 50px 20px }`);

	moved.box("red", [50, 20, 100, 100]);

	const scaled = draw(box, `${base} .a { scale: 2; transform-origin: 0 0 }`);

	scaled.box("red", [0, 0, 200, 200]);

	// 個別の指定は `transform` より外側に掛かる。
	const both = draw(box, `${base} .a { translate: 100px; scale: 0.5; transform: translateX(100px) }`);

	both.box("red", [175, 25, 50, 50]);

	// 長さ 0 の動きは最初から終わった状態になり、`forwards` で最後の値を保つ。
	const animated = draw(box, `
		${base}
		@keyframes slide { to { translate: 200px } }
		.a {
			animation-name: slide; animation-duration: 0s;
			animation-fill-mode: forwards; animation-timing-function: linear;
		}
	`);

	animated.box("red", [200, 0, 100, 100]);

	// 名前が `none` なら動かさない。
	const stopped = draw(box, `
		${base}
		@keyframes slide { to { translate: 200px } }
		.a { animation: slide 0s forwards; animation-name: none }
	`);

	stopped.box("red", [0, 0, 100, 100]);
});
