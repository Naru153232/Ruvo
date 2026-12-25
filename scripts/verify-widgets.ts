/**
 * ウィジェットの設定と使用の有無を変え、配布版に受け口や拡張機能が入る条件を調べる。
 * 使い方: verify-widgets.ts <ruvo> <android|ios|macos> [Android の Build-Tools]
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const [command, platform, tools] = process.argv.slice(2);
const cli = resolve(command ?? "target/release/ruvo");

assert(["android", "ios", "macos"].includes(platform), "対象は android、ios、macos です");
assert(platform !== "android" || tools, "Android SDK の Build-Tools を指定してください");

const work = mkdtempSync(join(tmpdir(), "ruvo-widgets-"));
const app = join(work, "app");

/** パスと値を別々の引数で渡し、出力を受け取る。 */
function run(executable: string, ...args: string[]): string {
	return execFileSync(executable, args, { encoding: "utf8", timeout: 900000 });
}

/** 設定にウィジェットを2つ書くか、何も書かない。 */
function configure(enabled: boolean): void {
	const widgets = enabled
		? ', widgets: [{ name: "today", title: "今日 <1>" }, ' +
			'{ name: "week", title: "今週", size: "medium" }]'
		: "";

	writeFileSync(join(app, "ruvo.config.ts"),
		"/** ウィジェットの有無だけを変える一時アプリ。 */\n" +
		'export default { appId: "dev.ruvo.verify.widgets"' + widgets + " };\n");
}

/** 中身を送る画面か、送らない画面にする。 */
function source(used: boolean): void {
	const update = used
		? 'Widgets.update("today", <View><Text>確認</Text></View>).catch(() => {});'
		: "";

	writeFileSync(join(app, "src/App.tsx"), `/** 確認用の画面。 */
import { Button, Text, View } from "ruvo";
${used ? 'import { Widgets } from "ruvo/widgets";' : ""}

/** 押すとウィジェットの中身を送る。 */
export default function App() {
	return <View><Button onPress={() => { ${update} }}><Text>送る</Text></Button></View>;
}
`);
}

/** APK の受け口、配置ファイル、開発版との違いを調べる。 */
function checkAndroid(expected: boolean): void {
	const apk = join(app, "dist/android/Ruvo.apk");
	const aapt = join(tools, "aapt2");
	const manifest = run(aapt, "dump", "xmltree", "--file", "AndroidManifest.xml", apk);
	const files = run("unzip", "-Z1", apk);

	assert.equal(manifest.includes("dev.ruvo.shell.WidgetProvider$Slot2"), expected);
	assert.equal(manifest.includes("WidgetProvider$Slot3"), false);
	assert.equal(files.includes("res/xml/ruvo_widget_2.xml"), expected);
	assert.equal(files.includes("res/layout/ruvo_widget_root.xml"), expected);
}

/** 拡張機能、ライブラリ、名前の一覧、署名を調べる。 */
function checkApple(expected: boolean): void {
	const bundle = join(app, "dist", platform, "Ruvo.app");
	const contents = platform === "macos" ? join(bundle, "Contents") : bundle;
	const appex = join(contents, "PlugIns/RuvoWidgets.appex");

	assert.equal(existsSync(appex), expected);
	assert.equal(existsSync(join(contents, "Frameworks/libRuvoWidgets.dylib")), expected);
	run("codesign", "--verify", "--strict", "--deep", bundle);

	if (!expected) {
		return;
	}

	const plist = JSON.parse(run("plutil", "-convert", "json", "-o", "-",
		join(contents, "Info.plist")));
	const info = platform === "macos" ? join(appex, "Contents/Info.plist") : join(appex, "Info.plist");
	const extension = JSON.parse(run("plutil", "-convert", "json", "-o", "-", info));

	assert.deepEqual(plist.RuvoWidgets, ["today", "week"]);
	assert.equal(extension.CFBundleIdentifier, "dev.ruvo.verify.widgets.widgets");
	assert.equal(extension.NSExtension.NSExtensionPointIdentifier, "com.apple.widgetkit-extension");
}

/** 条件を1つ適用してビルドし、機能の判定と成果物を照合する。 */
function verify(enabled: boolean, used: boolean): void {
	configure(enabled);
	source(used);

	const expected = enabled && used;
	const info = JSON.parse(run(cli, "inspect", "--root", app, "--json"));

	assert.equal(info.nativeFeatures.widgets, expected);
	run(cli, "build", platform, "--root", app);

	if (platform === "android") {
		checkAndroid(expected);
	} else {
		checkApple(expected);
	}

	console.log("成功", platform, { enabled, used });
}

try {
	run(cli, "create", app);
	verify(true, true);
	verify(false, true);
	verify(true, false);
} finally {
	rmSync(work, { recursive: true, force: true });
}
