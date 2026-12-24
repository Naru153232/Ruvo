/**
 * CSS の url() が指すファイルを素材として送り、指定を velix-asset:<id> に置き換えることを確かめる。
 * 作業フォルダにはテスト専用の一時ディレクトリを使う。画像は合成した 1 画素の PNG。
 *
 * 使い方: node scripts/verify-css-url.ts [velix の実行ファイル]
 */
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-css-url-"));
const project = join(scratch, "example");

/** 1 画素の透明な PNG。 */
const pixel = Buffer.from(
	"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==",
	"base64",
);

/** velix inspect --json のうち、照合に使う項目。 */
type Inspection = {
	modules: { id: string }[];
	styles: { id: string; css?: string }[];
};

/** プロジェクトの中にファイルを書く。途中のフォルダも作る。 */
function write(path: string, data: string | Buffer): void {
	const file = join(project, path);

	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(file, data);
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

const app = `import { View } from "velix";
import "./styles/app.css";

export default function App() {
	return <View className="card" />;
}
`;

const css = `/* url(ignored.png) はコメントなので書き換えない */
.card {
	background-image: url(../images/tile.png?v=2);
	border-image-source: url("../images/tile.png");
	mask-image: url("data:image/png;base64,AAAA");
}
`;

try {
	execFileSync(cli, ["create", project]);
	write("images/tile.png", pixel);
	write("styles/app.css", css);
	write("src/App.tsx", app.replace("./styles", "../styles"));

	run("check");

	const info: Inspection = JSON.parse(run("inspect", "--json"));

	assert(
		info.modules.some((item) => item.id === "images/tile.png"),
		"url() の画像が素材になっていない",
	);

	// 見つからないファイルと、素材でないファイルは診断になる。
	write("styles/app.css", ".card { background-image: url(../images/missing.png); }\n");
	assert.match(failure("check"), /missing\.png/);

	write("images/data.txt", "text");
	write("styles/app.css", ".card { background-image: url(../images/data.txt); }\n");
	assert.match(failure("check"), /data\.txt/);
} finally {
	rmSync(scratch, { recursive: true, force: true });
}

console.log("CSS の url() を確認しました");
