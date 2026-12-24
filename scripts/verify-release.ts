// `build --release` が、指定の不足を時間のかかる処理の前に知らせ、合言葉を出さないことを確かめる。
// 本物の鍵と証明書は使わない。使い方: node --experimental-strip-types scripts/verify-release.ts <velix の CLI>
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const work = mkdtempSync(join(tmpdir(), "velix-release-"));
const app = join(work, "app");
const secret = "dummy-password-for-check";

/** 署名の環境変数を引き継がずに CLI を実行し、失敗の出力を返す。 */
function failure(config: string, ...args: string[]): string {
	const env = Object.fromEntries(
		Object.entries(process.env).filter(([name]) => !/^VELIX_(ANDROID|IOS)_/.test(name)),
	);

	writeFileSync(join(app, "velix.config.ts"), `export default { ${config} };\n`);
	const result = spawnSync(cli, ["build", ...args, "--root", app], {
		encoding: "utf8", timeout: 600000, env: { ...env, VELIX_ANDROID_KEYSTORE_PASSWORD: secret },
	});
	const output = result.stdout + result.stderr;

	assert.notEqual(result.status, 0, output);
	assert.ok(!output.includes(secret), "合言葉が出力されました");
	return output;
}

try {
	assert.equal(spawnSync(cli, ["create", app], { encoding: "utf8" }).status, 0);
	const id = 'appId: "dev.velix.verify.release"';

	assert.match(failure("", "android", "--release"), /appId/);
	assert.match(failure(id, "android", "--release"), /VELIX_ANDROID_KEYSTORE/);
	assert.match(failure(id, "android", "--release", "--format", "apk"), /aab/);
	assert.match(failure(id, "ios", "--release"), /VELIX_IOS_IDENTITY/);
	assert.match(failure(id, "web", "--release"), /--release/);
	assert.match(failure(`${id}, buildNumber: 0`, "android", "--release"), /buildNumber/);
	// 拡張機能を持つアプリは、専用のプロファイルがないと組み立て前に止まる。
	writeFileSync(join(app, "profile.mobileprovision"), "dummy");
	// 組み立て前に止まるので、PNG は大きさを読む先頭の部分だけでよい。
	writeFileSync(join(app, "icon.png"), Buffer.from([
		0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52,
		0, 0, 4, 0, 0, 0, 4, 0, 8, 2, 0, 0, 0,
	]));
	writeFileSync(join(app, "src/App.tsx"), `import { Text } from "velix";
import { Widgets } from "velix/widgets";
/** ウィジェットの SDK を使う。 */
export default function App() {
	return <Text>{Widgets.isAvailable() ? "対応" : "非対応"}</Text>;
}
`);

	if (process.platform === "darwin") {
		const signing = 'signing: { ios: { identity: "dummy", provisioningProfile: "profile.mobileprovision" } }';
		const widgets = 'widgets: [{ name: "today", title: "今日" }]';

		assert.match(
			failure(`${id}, icon: "icon.png", ${signing}, ${widgets}`, "ios", "--release"),
			/VELIX_IOS_WIDGET_PROVISIONING_PROFILE/,
		);
	}

	console.log("提出用ビルドの指定の確認に成功しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
