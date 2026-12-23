/** 検査用の小さな APK を作り、今回生成した対象アプリの中でだけ端末機能を検査する。 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";

const runner = "dev.velix.checks.VelixChecks";

/** CLI と同様に番号が一番大きい正式版のツールを選ぶ。 */
function latest(parent: string, filter: RegExp, file: string): string {
	const names = readdirSync(parent).filter((name) =>
		filter.test(name) && existsSync(join(parent, name, file)));

	names.sort((a, b) => b.localeCompare(a, "en", { numeric: true }));
	assert(names.length, parent + " に " + file + " が必要です");

	return join(parent, names[0]);
}

/** SDK に同梱されたビルドツールと JDK だけを使う。 */
function compile(dir: string, id: string, target: string): string {
	const sdk = process.env.ANDROID_HOME ?? process.env.ANDROID_SDK_ROOT ??
		join(homedir(), "Library/Android/sdk");
	const tools = latest(join(sdk, "build-tools"), /^\d+\.\d+\.\d+$/, "aapt2");
	const platform = latest(join(sdk, "platforms"), /^android-\d+(?:\.\d+)?$/, "android.jar");
	const lib = join(platform, "android.jar");
	const java = process.env.JAVA_HOME ? join(process.env.JAVA_HOME, "bin") : "";
	const userHome = process.env.ANDROID_USER_HOME ?? join(homedir(), ".android");
	const debug = join(userHome, "debug.keystore");
	const source = resolve("scripts/mobile/android/VelixChecks.java");

	/** 引数をシェルで展開せず、テスト専用の場所だけに出力する。 */
	function run(command: string, ...args: string[]): void {
		execFileSync(command, args, { cwd: dir, stdio: "inherit", timeout: 60000 });
	}

	mkdirSync(dir);
	mkdirSync(join(dir, "classes"));
	writeFileSync(join(dir, "AndroidManifest.xml"), `<!-- 今回の仮想端末検査用。権限を追加しない。 -->
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="${id}">
	<application android:allowBackup="false" />
	<instrumentation android:name="${runner}" android:targetPackage="${target}" />
</manifest>`);
	run(join(java, "javac"), "-encoding", "UTF-8", "--release", "11", "-Xlint:-options",
		"-classpath", lib, "-d", "classes", source,
		resolve("scripts/mobile/android/CameraChecks.java"));
	run(join(java, "jar"), "cf0M", "tests.jar", "-C", "classes", ".");
	run(join(java, "java"), "-cp", join(tools, "lib/d8.jar"), "com.android.tools.r8.D8",
		"--min-api", "26", "--lib", lib, "--output", ".", "tests.jar");
	run(join(tools, "aapt2"), "link", "-I", lib, "--manifest", "AndroidManifest.xml",
		"--min-sdk-version", "26", "--target-sdk-version", "35", "-o", "runner.apk");
	run(join(java, "jar"), "uf", "runner.apk", "classes.dex");
	run(join(tools, "zipalign"), "4", "runner.apk", "check.apk");
	// インストールした同梱版と同じ開発用の署名を使う。配布用の署名には対応しない。
	run(join(java, "java"), "-jar", join(tools, "lib/apksigner.jar"), "sign",
		"--ks", debug, "--ks-key-alias", "androiddebugkey", "--ks-pass", "pass:android",
		"--key-pass", "pass:android", "check.apk");
	return join(dir, "check.apk");
}

/** 検査専用のアプリ ID と実行結果を照合し、成功・失敗にかかわらずテスト APK を外す。 */
export function verifyInput(
	root: string,
	target: string,
	adb: (...args: string[]) => string,
): void {
	assert.match(
		target,
		/^dev\.velix\.verify\.v\d+\.(input|touch|notifications|denied|camera|location)$/,
	);

	const id = target + ".tests";
	const apk = compile(join(root, id), id, target);

	assert.equal(adb("shell", "pm", "list", "packages", id).trim(), "");
	assert.match(adb("install", "-t", apk), /Success/);

	try {
		const result = adb("shell", "am", "instrument", "-w", "-r", id + "/" + runner);

		assert.match(result, /INSTRUMENTATION_CODE: -1\s*$/);
		assert(result.includes("OK " + target), result);
		console.log("端末 API の検査に成功しました", target);
	} finally {
		assert.match(adb("uninstall", id), /Success/);
	}
}
