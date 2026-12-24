/**
 * npm のアイコン部品の表示を、画面なしのホストで確かめる。同じ見た目になる `View` の画像と、画素を比べる。
 * パッケージは実物の書き方をまねて合成したもので、npm からは取得しない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-icons.ts [velix の場所]
 */
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-icons-"));
const project = join(scratch, "example");
let count = 0;

/** velix inspect --json のうち、照合に使う項目。 */
type Inspection = {
	modules: { id: string }[];
};

/** プロジェクトの中にファイルを書く。途中のフォルダも作る。 */
function write(path: string, text: string): void {
	const file = join(project, path);

	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(file, text);
}

/** 副作用のない ES モジュールのパッケージとして登録する。 */
function describe(name: string, entry: string): void {
	const manifest = { name, version: "1.0.0", type: "module", sideEffects: false, exports: entry };

	write(`node_modules/${name}/package.json`, JSON.stringify(manifest));
}

/** 画面のソースを書く。 */
function show(imports: string, element: string): void {
	write(
		"src/App.tsx",
		`import { View } from "velix";
${imports}

export default function App() {
	return <View>${element}</View>;
}
`,
	);
}

/** 画面を描いて、PNG の内容を返す。 */
function capture(imports: string, element: string): Buffer {
	const output = join(scratch, `${count++}.png`);

	show(imports, element);
	execFileSync(cli, ["test", "--frozen", "--size", "200x200", "--snapshot", output], {
		cwd: project,
		stdio: "pipe",
	});

	return readFileSync(output);
}

/** 1色の四角形を描く。 */
function box(color: string, size: number): Buffer {
	const style = `{ width: ${size}, height: ${size}, backgroundColor: "${color}" }`;

	return capture("", `<View style={${style}} />`);
}

/** 最後に書いた画面が読み込むモジュールの id を返す。 */
function modules(): string[] {
	const output = execFileSync(cli, ["inspect", "--json"], { cwd: project, encoding: "utf8" });

	return (JSON.parse(output) as Inspection).modules.map((module) => module.id);
}

try {
	execFileSync(cli, ["create", project], { stdio: "pipe" });

	// 絵柄ごとにファイルを分け、入口で公開し直すパッケージ。
	describe("split-icons", "./index.js");
	write(
		"node_modules/split-icons/index.js",
		"export { default as Square } from \"./square.js\";\n"
			+ "export { default as Unused } from \"./unused.js\";\n",
	);
	write(
		"node_modules/split-icons/create.js",
		`import { createElement, forwardRef } from "react";
export default (nodes) => forwardRef(({ color = "currentColor", size = 24, ...rest }, ref) =>
	createElement(
		"svg",
		{ ref, xmlns: "http://www.w3.org/2000/svg", width: size, height: size, viewBox: "0 0 24 24", fill: color, ...rest },
		nodes.map(([tag, attributes]) => createElement(tag, attributes)),
	));
`,
	);

	for (const name of ["square", "unused"]) {
		write(
			`node_modules/split-icons/${name}.js`,
			"import create from \"./create.js\";\n"
				+ "export default create([[\"path\", { d: \"M0 0H24V24H0Z\", key: \"a\" }]]);\n",
		);
	}

	const split = `// @ts-ignore: 型定義のない合成したパッケージ。
import { Square } from "split-icons";`;
	const red = box("#ff0000", 48);

	assert.deepEqual(capture(split, `<Square size={48} color="#ff0000" />`), red, "色と大きさの指定");

	const inherited = `<View style={{ color: "#ff0000" }}><Square size={48} /></View>`;

	assert.deepEqual(capture(split, inherited), red, "親の色");

	const loaded = modules();

	assert.ok(loaded.some((id) => id.endsWith("split-icons/square.js")), "使う絵柄");
	assert.ok(!loaded.some((id) => id.endsWith("split-icons/unused.js")), "使わない絵柄");

	// 一つの大きなファイルに、すべての絵柄を並べるパッケージ。
	const icons = Array.from({ length: 600 }, (_, index) => {
		const size = index + 1;

		return `export function Icon${index}(props) {
	return icon({ width: ${size}, height: ${size}, d: "M0 0H${size}V${size}H0Z" }, props);
}`;
	});

	describe("single-icons", "./index.mjs");
	write(
		"node_modules/single-icons/index.mjs",
		`import { jsx } from "react/jsx-runtime";
function icon({ d, ...size }, props) {
	return jsx("svg", { fill: "currentColor", ...size, ...props, children: jsx("path", { d }) });
}
${icons.join("\n")}
`,
	);

	const single = `// @ts-ignore: 型定義のない合成したパッケージ。
import { Icon47 } from "single-icons";`;

	assert.deepEqual(capture(single, `<Icon47 color="#ff0000" />`), red, "大きなファイル");
	assert.ok(modules().some((id) => id.endsWith("?export=Icon47")), "絵柄だけを取り出す");

	// Solid の書き方で、中身を innerHTML に渡すパッケージ。
	const manifest = {
		name: "solid-style-icons",
		version: "1.0.0",
		type: "module",
		sideEffects: false,
		exports: { solid: "./index.jsx", default: "./missing.js" },
	};

	write("node_modules/solid-style-icons/package.json", JSON.stringify(manifest));
	write(
		"node_modules/solid-style-icons/index.jsx",
		`import { splitProps } from "solid-js";
export function Square(props) {
	const [own, rest] = splitProps(props, ["size"]);
	return (
		<svg
			viewBox="0 0 24 24"
			fill="currentColor"
			width={own.size}
			height={own.size}
			{...rest}
			innerHTML={'<path d="M0 0H24V24H0Z"/>'}
		/>
	);
}
`,
	);

	const solid = `// @ts-ignore: 型定義のない合成したパッケージ。
import { Square } from "solid-style-icons";`;

	assert.deepEqual(capture(solid, `<Square size={48} color="#ff0000" />`), red, "Solid の書き方");

	const direct = `<svg width={48} height={48} fill="#ff0000"><rect width="48" height="48" /></svg>`;

	assert.deepEqual(capture("", direct), red, "TSX の svg");
	console.log("npm のアイコン: 成功");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
