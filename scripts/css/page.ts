/**
 * CSS の機能ごとの検査で使う、合成の画面。
 *
 * 一時プロジェクトに TSX と CSS を書き、`velix test --snapshot` の画像から色を読む。
 * 画面は 800 × 600、1 CSS ピクセルが 1 画素になる。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { inflateSync } from "node:zlib";

/** 赤、緑、青、不透明度。 */
export type Color = readonly [number, number, number, number];

/** 検査で使う、見分けやすい色。CSS にも同じ名前で書く。 */
export const colors = {
	red: [255, 0, 0, 255],
	lime: [0, 255, 0, 255],
	blue: [0, 0, 255, 255],
	yellow: [255, 255, 0, 255],
	white: [255, 255, 255, 255],
} as const satisfies Record<string, Color>;

/** 描画した画面。 */
export class Page {
	readonly width: number;
	readonly height: number;
	readonly pixels: Uint8Array;

	constructor(width: number, height: number, pixels: Uint8Array) {
		this.width = width;
		this.height = height;
		this.pixels = pixels;
	}

	/** 画素の色を返す。 */
	at(x: number, y: number): Color {
		const start = (y * this.width + x) * 4;
		const [r = 0, g = 0, b = 0, a = 0] = this.pixels.subarray(start, start + 4);

		return [r, g, b, a];
	}

	/** 四角形の内側の四隅がその色で、すぐ外側が違う色になることを確かめる。 */
	box(name: keyof typeof colors, [x, y, width, height]: [number, number, number, number]): void {
		const [right, bottom] = [x + width - 1, y + height - 1];
		const label = `${name} の四角形 ${[x, y, width, height]}`;

		for (const [px, py] of [[x, y], [right, y], [x, bottom], [right, bottom]] as const) {
			assert.deepEqual(this.at(px, py), colors[name], `${label} の内側 ${px},${py}`);
		}

		const outside = [[x - 1, y], [right + 1, y], [x, y - 1], [x, bottom + 1]] as const;

		for (const [px, py] of outside) {
			if (px >= 0 && py >= 0 && px < this.width && py < this.height) {
				assert.notDeepEqual(this.at(px, py), colors[name], `${label} の外側 ${px},${py}`);
			}
		}
	}
}

/** 一時プロジェクトを作り、検査の後に消す。CLI の場所はコマンドの最初の引数で変えられる。 */
export function check(title: string, body: (draw: (tsx: string, css: string) => Page) => void): void {
	const cli = resolve(process.argv[2] ?? "target/release/velix");
	const scratch = mkdtempSync(join(tmpdir(), "velix-css-"));
	const project = join(scratch, "page");
	let count = 0;

	const draw = (tsx: string, css: string): Page => {
		const image = join(scratch, `${count++}.png`);
		const source = [
			'import { View, Text } from "velix";',
			'import "./App.css";',
			"",
			"export default function App() {",
			`\treturn ${tsx};`,
			"}",
			"",
		];

		writeFileSync(join(project, "src/App.tsx"), source.join("\n"));
		writeFileSync(join(project, "src/App.css"), css);
		execFileSync(cli, ["test", "--frozen", "--snapshot", image], { cwd: project, stdio: "inherit" });
		return decode(readFileSync(image));
	};

	try {
		execFileSync(cli, ["create", project], { stdio: "inherit" });
		body(draw);
		console.log(`${title}: ${count} 画面の確認に成功しました`);
	} finally {
		rmSync(scratch, { recursive: true, force: true });
	}
}

/** 8 ビットの RGB か RGBA の PNG を RGBA にする。 */
function decode(png: Buffer): Page {
	const width = png.readUInt32BE(16);
	const height = png.readUInt32BE(20);
	const channels = png[25] === 6 ? 4 : 3;
	const parts: Buffer[] = [];

	assert.equal(png[24], 8, "8 ビットの画像");
	assert(png[25] === 6 || png[25] === 2, "RGB か RGBA の画像");

	for (let at = 8; at < png.length; at += 12 + png.readUInt32BE(at)) {
		if (png.toString("latin1", at + 4, at + 8) === "IDAT") {
			parts.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
		}
	}

	const rows = unfilter(inflateSync(Buffer.concat(parts)), width * channels, channels);
	const pixels = new Uint8Array(width * height * 4).fill(255);

	for (let index = 0; index < width * height; index++) {
		pixels.set(rows.subarray(index * channels, (index + 1) * channels), index * 4);
	}

	return new Page(width, height, pixels);
}

/** PNG の行ごとの差分を元の値に戻す。 */
function unfilter(data: Buffer, stride: number, channels: number): Uint8Array {
	const height = data.length / (stride + 1);
	const out = new Uint8Array(stride * height);

	for (let y = 0; y < height; y++) {
		const kind = data[y * (stride + 1)];

		for (let x = 0; x < stride; x++) {
			const at = y * stride + x;
			const left = x >= channels ? out[at - channels]! : 0;
			const up = y > 0 ? out[at - stride]! : 0;
			const corner = x >= channels && y > 0 ? out[at - stride - channels]! : 0;
			const guess = [0, left, up, (left + up) >> 1, paeth(left, up, corner)][kind ?? 0] ?? 0;

			out[at] = data[y * (stride + 1) + 1 + x]! + guess;
		}
	}

	return out;
}

/** 左、上、左上から、PNG の決まりで一番近い値を選ぶ。 */
function paeth(left: number, up: number, corner: number): number {
	const guess = left + up - corner;
	const [a, b, c] = [left, up, corner].map((value) => Math.abs(guess - value)) as [number, number, number];

	if (a <= b && a <= c) {
		return left;
	}

	return b <= c ? up : corner;
}
