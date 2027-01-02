// 同梱版の実機能を検証するため、サンプルの内容を一時的な専用アプリに組み込む。
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const cli = resolve(process.env.CARGO_TARGET_DIR ?? "target", "release/ruvo");

/** 既存プロジェクトを変更せず、検査のために指定した ID でビルドする。 */
export function buildSample(root: string, os: "ios" | "android", name: string, id: string): string {
	const dir = join(root, name);

	execFileSync(cli, ["init", dir]);
	// init は npm の実行をアプリに任せる。この検査は同じソースの SDK と型でビルドする。
	const sdk = join(dir, "node_modules/ruvo");

	if (!existsSync(sdk)) {
		mkdirSync(join(dir, "node_modules"), { recursive: true });
		symlinkSync(resolve(import.meta.dirname, "../../packages/ruvo"), sdk, "junction");
	}

	const sample = name === "denied" ? "notifications" : name;
	const suffix = os === "android" ? id.match(/\.v(\d+)\./)?.[1].slice(-6) ?? "" : "";
	const label = sample === "notifications" ? "RuvoTeaTest" + suffix
		: sample === "location" ? "RuvoPosition" + suffix : "Ruvo";
	const permission = os === "android" && sample === "location"
		? ', permissions: { location: "approximate" }' : "";

	// 安全な保存、ガラス、日時選択、重ねる画面、メニューは、検査専用の小さなアプリで確かめる。
	const source = ["secrets", "glass", "dates", "overlays", "menus"].includes(sample)
		? join("scripts/mobile", sample) : join("examples", sample, "src");

	cpSync(source, join(dir, "src"), { recursive: true });
	writeFileSync(join(dir, "ruvo.config.ts"),
		'/** 今回の検証にだけ使うアプリ ID。 */\nimport { defineConfig } from "ruvo/config";\n' +
		'export default defineConfig({ name: "' + label + '", appId: "' + id + '"' +
		permission + ' });\n');
	execFileSync(cli, ["build", os, "--root", dir, "--optimize", "size"]);
	return join(dir, "dist", os, os === "ios" ? "Ruvo.app" : "Ruvo.apk");
}
