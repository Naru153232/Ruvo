/** 文字の影、`text-transform`、文字の形に切り抜いた背景を検査する。 */
import assert from "node:assert/strict";
import { check, type Color } from "./page.ts";

const width = 200;
const height = 80;

check("文字の影、大文字への変換、文字の形の背景", (draw) => {
	/** 1つの文字列に CSS を付けて描き、条件に合う画素を数える。 */
	const count = (text: string, css: string, test: (color: Color) => boolean): number => {
		const base = ".root { font-size: 40px; line-height: 60px; background: white }";
		const page = draw(`<View class="root"><Text class="a">${text}</Text></View>`, `${base} .a { ${css} }`);
		let found = 0;

		for (let y = 0; y < height; y += 1) {
			for (let x = 0; x < width; x += 1) {
				found += Number(test(page.at(x, y)));
			}
		}

		return found;
	};
	const isRed = ([red, green, blue]: Color): boolean => red > 200 && green < 100 && blue < 100;
	const isDark = ([red]: Color): boolean => red < 128;

	assert.ok(count("II", "color: transparent; text-shadow: 4px 4px red", isRed) > 20, "透明な文字にも影を付ける");
	assert.ok(count("II", "color: transparent; text-shadow: 0 0 4px red, 0 0 red", isRed) > 20, "影を重ねる");
	assert.equal(
		count("ab", "text-transform: uppercase", isDark),
		count("AB", "", isDark),
		"大文字と同じ形になる",
	);

	const clipped = count("II", "color: transparent; background: red; background-clip: text", isRed);
	const whole = count("II", "color: transparent; background: red", isRed);

	assert.ok(clipped > 20 && clipped < whole / 2, "背景を文字の形だけに描く");
});
