/**
 * 配布版に使う機能だけが入り、容量が上限に収まることを検査する。
 *
 * CLI の実行ファイルと対象（linux、macos、web など）を引数に取る。同じアプリを SVG ありとなしで
 * ビルドし、判定された機能、実行ファイルの大きさ、同梱ファイルの形を比べる。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** 容量優先のカウンターの上限（バイト）。実測より 1 割ほど大きくしてある。 */
const LIMITS: Record<string, number> = { linux: 9_000_000, web: 1_400_000 };
/** 対象を指定しないときの上限。長期目標と同じ値。 */
const DEFAULT_LIMIT = 5_000_000;

const [cli, platform = "linux"] = process.argv.slice(2);

assert(cli, "引数に velix の実行ファイルを指定してください");

const examples = join(dirname(dirname(fileURLToPath(import.meta.url))), "examples");
/** 設定が SDK を相対パスで参照するので、examples と同じ深さに置く。 */
const app = mkdtempSync(join(examples, ".size-"));

/** フォルダ内のファイル長を合計する。 */
function measure(folder: string): number {
	let total = 0;

	for (const entry of readdirSync(folder, { recursive: true })) {
		const info = statSync(join(folder, entry.toString()));

		if (info.isFile()) {
			total += info.size;
		}
	}

	return total;
}

/** 容量を優先してビルドし、配布物の大きさを返す。 */
function build(): number {
	execFileSync(resolve(cli!), ["build", platform, "--root", app, "--optimize", "size"], {
		stdio: ["ignore", "ignore", "inherit"],
	});

	return measure(join(app, "dist", platform));
}

/** CLI が判定した機能を返す。 */
function features(): Record<string, unknown> {
	const output = execFileSync(resolve(cli!), ["inspect", "--json", "--root", app], { encoding: "utf8" });

	return JSON.parse(output).nativeFeatures;
}

try {
	cpSync(join(examples, "counter"), app, {
		recursive: true,
		filter: (source) => !source.endsWith("dist"),
	});
	const small = build();
	const limit = LIMITS[platform] ?? DEFAULT_LIMIT;

	assert.equal(features().svg, false, "SVG を使わないアプリに SVG の処理が入ります");
	assert(small <= limit, `${platform} の容量 ${small} が上限 ${limit} を超えました`);

	writeFileSync(
		join(app, "src/mark.svg"),
		'<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><path d="M0 0h8v8z"/></svg>',
	);
	const entry = join(app, "src/App.tsx");
	const source = readFileSync(entry, "utf8");

	writeFileSync(entry, `import mark from "./mark.svg";\n${source}\nexport const markSource = mark;\n`);
	const large = build();

	assert.equal(features().svg, true, "SVG の素材があるのに SVG の処理が入りません");
	assert(large > small, "SVG を足しても大きさが変わりません");
	console.log(platform, "の容量を検査しました。SVG なし", small, "あり", large);
} finally {
	rmSync(app, { recursive: true, force: true });
}
