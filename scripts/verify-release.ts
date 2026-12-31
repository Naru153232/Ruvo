// `build --release` が、指定の不足を時間のかかる処理の前に知らせ、合言葉を出さないことを確かめる。
// 本物の鍵と証明書は使わない。使い方: node --experimental-strip-types scripts/verify-release.ts <ruvo の CLI>
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-release-"));
const app = join(work, "app");
const secret = "dummy-password-for-check";

/** 自動で鍵を作成しないよう、存在しないキーストアを指定して入力エラーを調べる。 */
function failure(config: string, ...args: string[]): string {
	const env = Object.fromEntries(
		Object.entries(process.env).filter(([name]) => !/^RUVO_(ANDROID|IOS)_/.test(name)),
	);

	writeFileSync(join(app, "ruvo.config.ts"), `export default { ${config} };\n`);
	const result = spawnSync(cli, ["build", ...args, "--root", app], {
		encoding: "utf8",
		timeout: 600000,
		env: {
			...env, RUVO_NO_UPDATE: "1", RUVO_ANDROID_KEYSTORE: join(work, "missing.jks"),
			RUVO_ANDROID_KEYSTORE_PASSWORD: secret,
		},
	});
	const output = result.stdout + result.stderr;

	assert.ifError(result.error);
	assert.equal(result.status, 1, output);
	assert.ok(!output.includes(secret), "合言葉が出力されました");
	return output;
}

try {
	assert.equal(spawnSync(cli, ["init", app], { encoding: "utf8" }).status, 0);
	const id = 'appId: "dev.ruvo.verify.release"';

	assert.match(failure("", "android", "--release"), /appId/);
	assert.match(failure(id, "android", "--release"), /RUVO_ANDROID_KEY_ALIAS/);
	const android = 'signing: { android: { keyAlias: "dummy" } }';

	assert.match(failure(`${id}, ${android}`, "android", "--release"), /missing\.jks/);
	assert.match(failure(id, "android", "--release", "--format", "apk"), /aab/);
	// iOS は Mac でしかビルドできないため、他の OS では Mac が必要という案内になる。
	assert.match(
		failure(id, "ios", "--release"),
		process.platform === "darwin" ? /icon/ : /Xcode/,
	);
	assert.match(failure(id, "web", "--release"), /--release/);
	assert.match(failure(`${id}, buildNumber: 0`, "android", "--release"), /buildNumber/);
	// 拡張機能を持つアプリは、専用のプロファイルがないと組み立て前に止まる。
	writeFileSync(join(app, "profile.mobileprovision"), "dummy");
	// 組み立て前に止まるので、PNG は大きさを読む先頭の部分だけでよい。
	writeFileSync(join(app, "icon.png"), Buffer.from([
		0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52,
		0, 0, 4, 0, 0, 0, 4, 0, 8, 2, 0, 0, 0,
	]));
	writeFileSync(join(app, "src/App.tsx"), `import { Text } from "ruvo";
import { Widgets } from "ruvo/widgets";
/** ウィジェットの SDK を使う。 */
export default function App() {
	return <Text>{Widgets.isAvailable() ? "対応" : "非対応"}</Text>;
}
`);

	if (process.platform === "darwin") {
		const incomplete = 'signing: { ios: { identity: "dummy" } }';

		assert.match(
			failure(`${id}, icon: "icon.png", ${incomplete}`, "ios", "--release"),
			/signing\.ios\.provisioningProfile/,
		);
		const signing = 'signing: { ios: { identity: "dummy", provisioningProfile: "profile.mobileprovision" } }';
		const widgets = 'widgets: [{ name: "today", title: "今日" }]';

		assert.match(
			failure(`${id}, icon: "icon.png", ${signing}, ${widgets}`, "ios", "--release"),
			/RUVO_IOS_WIDGET_PROVISIONING_PROFILE/,
		);
	}

	console.log("提出用ビルドの指定の確認に成功しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
