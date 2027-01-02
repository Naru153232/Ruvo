// 同梱版の実機能を検証するため、サンプルの内容を一時的な専用アプリに組み込む。
import { execFileSync } from "node:child_process";
import { cpSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const cli = resolve(process.env.CARGO_TARGET_DIR ?? "target", "release/ruvo");

/** 既存プロジェクトを変更せず、検査のために指定した ID でビルドする。 */
export function buildSample(root: string, os: "ios" | "android", name: string, id: string): string {
	const dir = join(root, name);

	execFileSync(cli, ["init", dir]);

	const sample = name === "denied" ? "notifications" : name;
	const suffix = os === "android" ? id.match(/\.v(\d+)\./)?.[1].slice(-6) ?? "" : "";
	const label = sample === "notifications" ? "RuvoTeaTest" + suffix
		: sample === "location" ? "RuvoPosition" + suffix : "Ruvo";
	const permission = os === "android" && sample === "location"
		? ', permissions: { location: "approximate" }' : "";

	// 安全な保存、ガラスの表示、日時選択は、検査専用の小さなアプリで確かめる。
	const source = sample === "secrets" || sample === "glass" || sample === "dates"
		? join("scripts/mobile", sample) : join("examples", sample, "src");

	cpSync(source, join(dir, "src"), { recursive: true });
	writeFileSync(join(dir, "ruvo.config.ts"),
		'/** 今回の検証にだけ使うアプリ ID。 */\nimport { defineConfig } from "ruvo/config";\n' +
		'export default defineConfig({ name: "' + label + '", appId: "' + id + '"' +
		permission + ' });\n');
	execFileSync(cli, ["build", os, "--root", dir, "--optimize", "size"]);
	return join(dir, "dist", os, os === "ios" ? "Ruvo.app" : "Ruvo.apk");
}
