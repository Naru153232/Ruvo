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
	const match = readFileSync(file, "utf8").match(/```tsx?\n([\s\S]*?)\n```/);

	assert(match, file);
	return match[1] + "\n";
}

/** 生成直後のプロジェクトを用意して `work` に渡す。CLI の場所は第1引数。 */
export function withApp(work: (app: App) => void): void {
	const cli = resolve(process.argv[2] ?? "target/release/velix");
	const scratch = mkdtempSync(join(tmpdir(), "velix-verify-"));
	const project = join(scratch, "app");

	/** 失敗した場合は CLI の診断を表示して止める。 */
	const run = (...args: string[]): string =>
		execFileSync(cli, args, {
			cwd: project,
			encoding: "utf8",
			stdio: ["ignore", "pipe", "inherit"],
		});

	try {
		execFileSync(cli, ["create", project]);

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
				run("test", ...actions);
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
