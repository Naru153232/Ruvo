/**
 * SVG の表示を、画面なしのホストで確かめる。同じ見た目になる `View` の画像と、画素を比べる。
 *
 * 使い方: node --experimental-strip-types scripts/verify-svg.ts [velix の場所]
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-svg-"));
const project = join(scratch, "example");
const source = join(project, "src/picture.svg");
let count = 0;

/** 中身を渡して、100 × 100 の SVG を作る。 */
function svg(content: string): string {
	const attributes = `xmlns="http://www.w3.org/2000/svg" width="100" height="100"`;

	return `<svg ${attributes}>${content}</svg>`;
}

/** 画面を描いて、PNG の内容を返す。 */
function capture(element: string): Buffer {
	const output = join(scratch, `${count++}.png`);
	const app = `
import { Image, View } from "velix";
import picture from "./picture.svg";

// 画像を使わない画面でも、未使用の import として型検査で失敗しないようにする。
export const unused = [Image, picture];

export default function App() {
	return <View>${element}</View>;
}
`;

	writeFileSync(join(project, "src/App.tsx"), app);
	execFileSync(cli, ["test", "--frozen", "--size", "200x200", "--snapshot", output], {
		cwd: project,
		stdio: "pipe",
	});

	return readFileSync(output);
}

/** SVG を指定の大きさで描く。 */
function picture(content: string, size = 100): Buffer {
	writeFileSync(source, content);

	return capture(`<Image src={picture} alt="" style={{ width: ${size}, height: ${size} }} />`);
}

/** 1色の四角形を描く。 */
function box(color: string, size = 100): Buffer {
	const style = `{ width: ${size}, height: ${size}, backgroundColor: "${color}" }`;

	return capture(`<View style={${style}} />`);
}

try {
	execFileSync(cli, ["create", project], { stdio: "pipe" });
	writeFileSync(source, svg(""));

	const red = `<rect width="100" height="100" fill="#ff0000"/>`;
	const empty = capture("");

	assert.deepEqual(picture(svg(red)), box("#ff0000"), "塗り");
	assert.deepEqual(picture(svg(red), 200), box("#ff0000", 200), "拡大");

	const scaled = `<g transform="scale(10)"><path d="M0 0H10V10H0Z" fill="#ff0000"/></g>`;

	assert.deepEqual(picture(svg(scaled)), box("#ff0000"), "変形とパス");

	const line = `<path d="M0 50H100" stroke="#ff0000" stroke-width="100"/>`;

	assert.deepEqual(picture(svg(line)), box("#ff0000"), "線");

	const clip = `<clipPath id="c"><rect width="50" height="50"/></clipPath>`;
	const clipped = `${clip}<g clip-path="url(#c)">${red}</g>`;

	assert.deepEqual(picture(svg(clipped)), box("#ff0000", 50), "切り抜き");

	const stops = `<stop stop-color="#ff0000"/><stop offset="1" stop-color="#0000ff"/>`;

	for (const kind of ["linearGradient", "radialGradient"]) {
		const gradient = `<${kind} id="g">${stops}</${kind}>`;
		const drawn = picture(svg(`${gradient}<rect width="100" height="100" fill="url(#g)"/>`));

		assert.notDeepEqual(drawn, empty, kind);
		assert.notDeepEqual(drawn, box("#ff0000"), kind);
	}

	// 描けない機能があっても、残りは描く。
	assert.deepEqual(picture(svg(`${red}<text y="50">文字</text>`)), box("#ff0000"), "文字");
	// 壊れたファイルでも、画面は止まらない。
	assert.deepEqual(picture("<svg"), empty, "壊れたファイル");
	console.log("SVG: 成功");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
