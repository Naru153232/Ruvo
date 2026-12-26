/**
 * 機能ごとの検証で共通の操作。一時的なプロジェクトを作り、アプリを差し替えて CLI で調べる。
 * 作業フォルダはテスト専用の一時ディレクトリを使い、終了時に削除する。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

/** 一つのアプリに対する操作。 */
export type App = {
	/** `src/App.tsx` を差し替える。`css` を渡すと `src/test.css` に置いて取り込む。 */
	write(source: string, css?: string): void;
	/** 型、TSX、CSS、依存を検査する。 */
	check(): void;
	/** 画面を開かずに、`--press`、`--tap`、`--expect` を順に実行する。 */
	test(...actions: string[]): void;
	/** 変換後のモジュール ID の一覧。 */
	modules(): string[];
};

/** ガイドの最初の TypeScript または TSX のコードブロックを取り出す。 */
export function snippet(file: string): string {
	// ruvo.config.ts の例は画面のコードではないので飛ばす。
	const blocks = readFileSync(file, "utf8").matchAll(/```tsx?\n([\s\S]*?)\n```/g);
	const screens = [...blocks].filter((block) => !block[1].includes("defineConfig("));
	// 説明の断片より先に、アプリ一式の例を使う。
	const match = screens.find((block) => block[1].includes("export default function")) ?? screens[0];

	assert(match, file);
	return match[1] + "\n";
}

/**
 * CLI はすべての操作の後に表示を確かめる。途中の表示も確かめられるように、
 * 検査の後に操作が続く指定は、そこまでの操作を再現する複数回の実行に分ける。
 */
function stages(args: string[]): string[][] {
	const done: string[] = [];
	const runs: string[][] = [];
	let expects: string[] = [];

	for (let at = 0; at < args.length; at += 2) {
		const pair = args.slice(at, at + 2);

		if (pair[0] === "--expect") {
			expects.push(...pair);
			continue;
		}

		if (expects.length > 0) {
			runs.push([...done, ...expects]);
			expects = [];
		}

		done.push(...pair);
	}

	runs.push([...done, ...expects]);
	return runs;
}

/** 生成直後のプロジェクトを用意して `work` に渡す。CLI の場所は第1引数。 */
export function withApp(work: (app: App) => void): void {
	const cli = resolve(process.argv[2] ?? "target/release/ruvo");
	const scratch = mkdtempSync(join(tmpdir(), "ruvo-verify-"));
	const project = join(scratch, "app");

	/** 失敗した場合は CLI の診断を表示して止める。 */
	const run = (...args: string[]): string =>
		execFileSync(cli, args, {
			cwd: project,
			encoding: "utf8",
			stdio: ["ignore", "pipe", "inherit"],
		});

	try {
		execFileSync(cli, ["init", project]);

		work({
			write(source, css) {
				if (css !== undefined) {
					writeFileSync(join(project, "src/test.css"), css);
				}

				const head = css === undefined ? "" : 'import "./test.css";\n';

				writeFileSync(join(project, "src/App.tsx"), head + source);
			},
			check() {
				run("check");
			},
			test(...actions) {
				for (const args of stages(actions)) {
					run("test", ...args);
				}
			},
			modules() {
				const info: { modules: { id: string }[] } = JSON.parse(run("inspect", "--json"));

				return info.modules.map((item) => item.id);
			},
		});
	} finally {
		rmSync(scratch, { recursive: true, force: true });
	}
}
