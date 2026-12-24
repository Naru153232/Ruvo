/**
 * Platform.os と Platform.select がホストの名前に合う値を返すことと、
 * 端末別の CSS を compiler が条件で囲んで送ることを調べる。
 *
 * 使い方: node scripts/verify-platform.ts [velix の実行ファイル]
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { OS, Platform } from "../packages/velix/src/environment.ts";

/** ホストの名前を差し替える。 */
function host(name: string): void {
	(globalThis as any).__velix = { hostInfo: { name } };
}

const choices = { [OS.MacOS]: "mac", mobile: "mobile", desktop: "desktop", default: "other" };

host("macos");
assert.equal(Platform.os, OS.MacOS);
assert.equal(Platform.isDesktop, true);
assert.equal(Platform.select(choices), "mac");

host("windows");
assert.equal(Platform.select(choices), "desktop");

host("ios");
assert.equal(Platform.isMobile, true);
assert.equal(Platform.select(choices), "mobile");

host("web");
assert.equal(Platform.select(choices), "other");

host("toaster");
assert.equal(Platform.os, OS.Unknown);
// ここからは、作成した一時プロジェクトを CLI で変換する。
const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-platform-"));
const project = join(scratch, "example");

/** プロジェクトの src にファイルを書く。 */
function write(name: string, data: string): void {
	writeFileSync(join(project, "src", name), data);
}

/** 変換した内容を受け取る。 */
function inspect(): { styles: { id: string; css?: string }[] } {
	return JSON.parse(execFileSync(cli, ["inspect", "--json"], { cwd: project, encoding: "utf8" }));
}

try {
	execFileSync(cli, ["create", project]);
	write("App.module.css", ".container { padding: 8px; }\n");
	write("App.ios.module.css", ".container { padding: 16px; }\n");
	write("App.desktop.module.css", ".wide { width: 400px; }\n");
	write("App.tsx", `import { View } from "velix";
import styles from "./App.module.css";

export default function App() {
	return <View className={styles.container}><View className={styles.wide} /></View>;
}
`);

	const ids = inspect().styles.map((style) => style.id);

	// 元のファイル、まとめ指定、OS の指定の順に重なる。
	assert.deepEqual(
		ids.filter((id) => id.includes("App.")),
		["src/App.module.css", "src/App.desktop.module.css", "src/App.ios.module.css"],
	);

	write("App.ios.module.css", "@import \"./App.module.css\";\n");
	assert.throws(() => execFileSync(cli, ["check"], { cwd: project, stdio: "pipe" }));
} finally {
	rmSync(scratch, { recursive: true, force: true });
}

console.log("端末の判定と端末別の CSS を確認しました");
