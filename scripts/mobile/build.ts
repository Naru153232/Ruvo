// 同梱版の実機能を検証するため、サンプルの内容を一時的な専用アプリに組み込む。
import { execFileSync } from "node:child_process";
import { cpSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const cli = resolve(process.env.CARGO_TARGET_DIR ?? "target", "release/velix");

/** 既存プロジェクトを変更せず、検査のために指定した ID でビルドする。 */
export function buildSample(root: string, os: "ios" | "android", name: string, id: string): string {
	const dir = join(root, name);

	execFileSync(cli, ["create", dir]);

	const sample = name === "denied" ? "notifications" : name;
	const suffix = os === "android" ? id.match(/\.v(\d+)\./)?.[1].slice(-6) ?? "" : "";
	const label = sample === "notifications" ? "VelixTeaTest" + suffix
		: sample === "location" ? "VelixPosition" + suffix : "Velix";
	const permission = os === "android" && sample === "location"
		? ', permissions: { location: "approximate" }' : "";

	cpSync(join("examples", sample, "src"), join(dir, "src"), { recursive: true });
	writeFileSync(join(dir, "velix.config.ts"),
		'/** 今回の検証にだけ使うアプリ ID。 */\nimport { defineConfig } from "velix/config";\n' +
		'export default defineConfig({ name: "' + label + '", appId: "' + id + '"' +
		permission + ' });\n');
	execFileSync(cli, ["build", os, "--root", dir, "--optimize", "size"]);
	return join(dir, "dist", os, os === "ios" ? "Velix.app" : "Velix.apk");
}
