/**
 * CommonJS のファイルと npm パッケージの読み込みを、生成直後のプロジェクトで確かめる。
 * 作業フォルダにはテスト専用の一時ディレクトリを使う。パッケージは合成したもので、npm からは取得しない。
 *
 * 使い方: node scripts/verify-commonjs.ts [velix の実行ファイル]
 */
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-commonjs-"));
const project = join(scratch, "example");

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

/** 標準出力を文字列で受け取る。 */
function run(...args: string[]): string {
	return execFileSync(cli, args, {
		cwd: project,
		encoding: "utf8",
		stdio: ["ignore", "pipe", "inherit"],
	});
}

/** 失敗するはずのコマンドの、標準エラー出力を返す。 */
function failure(...args: string[]): string {
	try {
		execFileSync(cli, args, { cwd: project, encoding: "utf8", stdio: "pipe" });
	} catch (error) {
		return String((error as { stderr?: unknown }).stderr ?? "");
	}

	assert.fail(args.join(" ") + " が成功した");
}

const app = `import { Text, View } from "velix";
// @ts-ignore: 型定義のない CommonJS を読み込む確認。
import total, { add } from "sum";
// @ts-ignore: 型定義のない CommonJS を読み込む確認。
import label from "label";
// @ts-ignore: 型定義のない CommonJS を読み込む確認。
import { double } from "./double.cjs";

export default function App() {
	return (
		<View>
			<Text>{label(add(1, 2))}</Text>
			<Text>{"合計 " + total([1, 2, 3])}</Text>
			<Text>{"倍 " + double(4)}</Text>
		</View>
	);
}
`;

try {
	execFileSync(cli, ["create", project]);

	// module.exports に関数を入れ、名前付きの値も足すパッケージ。別のファイルを require する。
	write("node_modules/sum/package.json", JSON.stringify({ main: "./index.js" }));
	write(
		"node_modules/sum/index.js",
		"const add = require(\"./add\");\n"
			+ "module.exports = function total(values) { return values.reduce(add, 0); };\n"
			+ "module.exports.add = add;\n",
	);
	write("node_modules/sum/add.js", "module.exports = function add(a, b) { return a + b; };\n");

	// exports の require 条件だけを持ち、__esModule の印と JSON の読み込みを使うパッケージ。
	write(
		"node_modules/label/package.json",
		JSON.stringify({ exports: { require: "./main.cjs" } }),
	);
	write(
		"node_modules/label/main.cjs",
		"Object.defineProperty(exports, \"__esModule\", { value: true });\n"
			+ "const words = require(\"./words.json\");\n"
			+ "exports.default = function label(value) { return words.prefix + value; };\n",
	);
	write("node_modules/label/words.json", JSON.stringify({ prefix: "答え " }));

	// プロジェクトの中の CommonJS のファイル。
	write("src/double.cjs", "exports.double = function double(value) { return value * 2; };\n");
	write("src/App.tsx", app);

	run("test", "--expect", "答え 3", "--expect", "合計 6", "--expect", "倍 8");

	const info: Inspection = JSON.parse(run("inspect", "--json"));
	const ids = info.modules.map((item) => item.id);

	for (const id of [
		"node_modules/sum/index.js",
		"node_modules/sum/add.js",
		"node_modules/label/main.cjs",
		"node_modules/label/words.json",
		"src/double.cjs",
	]) {
		assert(ids.includes(id), id + " がない: " + ids.join(", "));
	}

	// 見つからない依存は、CommonJS の読み込みであることを含めて知らせる。
	write("node_modules/sum/add.js", "module.exports = require(\"./missing\");\n");
	assert.match(failure("check"), /CommonJS/);
} finally {
	rmSync(scratch, { recursive: true, force: true });
}

console.log("CommonJS の読み込みを確認しました");
