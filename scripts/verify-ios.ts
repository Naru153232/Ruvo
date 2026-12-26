/**
 * 新しい iPhone シミュレーターにだけ同梱版と XCTest のランナーを入れる。
 * 指定された端末は同じ機種と OS を選ぶためだけに使い、データを複製しない。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildSample } from "./mobile/build.ts";
import { picture } from "./mobile/picture.ts";

/** simctl の一覧のうち、端末の選択に使う項目。 */
type Device = { udid: string; deviceTypeIdentifier?: string };

/** 検査専用端末の作成と削除に使う。既存端末を起動・停止しない。 */
function simulator(...args: string[]): string {
	return execFileSync("xcrun", ["simctl", ...args], {
		encoding: "utf8", timeout: 300000, maxBuffer: 8 * 1024 * 1024,
	}).trim();
}

/** 選択した参照端末か、利用できる新しい iOS の iPhone を使う。 */
function configuration(reference: string | undefined): [string, string] {
	const list = simulator("list", "devices", "available", "--json");
	const { devices }: { devices: Record<string, Device[]> } = JSON.parse(list);
	const versions = Object.keys(devices).filter((runtime) =>
		/\.iOS-(\d+)-/.test(runtime) && Number(runtime.split("-")[1]) >= 17);

	versions.sort((a, b) => b.localeCompare(a, "en", { numeric: true }));

	const found = versions.flatMap((runtime) => devices[runtime].filter((device) =>
		device.deviceTypeIdentifier?.includes(".iPhone-") &&
			(!reference || reference === device.udid))
		.map((device): [string, string] => [device.deviceTypeIdentifier!, runtime]));
	// 折りたたみの iPhone は横向きにしても画面の幅が変わらず、回転の検査に使えない。
	// 指定がなければ、新しい OS の順で、番号の付いた機種を先に選ぶ。
	const match = found.find(([type]) => /\.iPhone-\d/.test(type)) ?? found[0];

	assert(match, "iOS 17 以降の iPhone シミュレーターを準備してください");
	return match;
}

const cases: Record<string, string> = {
	counter: "testCounter", input: "testTyping", touch: "testTouches",
	navigation: "testNavigation", device: "testPalette", preferences: "testStorage",
	notifications: "testNotifications", denied: "testDenial", camera: "testCamera",
};
const selected = process.argv.length > 3 ? process.argv.slice(3) : Object.keys(cases);

assert(selected.every((name) => Object.hasOwn(cases, name)), "サンプルの名前を確認してください");

const names = [...new Set(selected)];

/** コードと設定だけを一時フォルダに移し、テスト専用プロジェクトを作る。 */
function prepare(root: string): string[] {
	cpSync("scripts/mobile/ios", root, { recursive: true });
	execFileSync("xcodegen", ["generate"], { cwd: root, stdio: "inherit" });
	return names.map((name) => buildSample(root, "ios", name, "dev.ruvo.verify." + name));
}

/** 選択されたアプリを入れ、同じ端末を使って一つずつ操作する。 */
function verify(root: string, id: string, apps: string[]): void {
	simulator("bootstatus", id, "-b");

	for (const app of apps) {
		simulator("install", id, app);
	}

	if (names.includes("camera")) {
		const file = join(root, "picture.png");

		writeFileSync(file, picture(1280, 640));
		simulator("addmedia", id, file);
	}

	const filters = names.map((name) => "-only-testing:RuvoUI/RuvoTests/" + cases[name]);

	test(root, id, "RuvoUI", filters);

	for (const [sample, target] of [["input", "InputTests"], ["navigation", "NavigationTests"]]) {
		if (names.includes(sample)) {
			// 画面の検査で保存された画面履歴やメモが残ると、最初の画面から始められない。
			simulator("uninstall", id, "dev.ruvo.verify." + sample);
			test(root, id, "RuvoAPI", ["-only-testing:RuvoAPI/" + target], sample);
		}
	}
}

/** 通常の画面操作を先に検査し、API を検査するサンプルごとに同梱版をホストへ移す。 */
function test(root: string, id: string, scheme: string, filters: string[], sample?: string): void {
	const report = join(root, (sample ?? "screens") + ".xcresult");
	const settings = sample ? ["RUVO_TEST_SAMPLE=" + sample] : [];

	execFileSync("xcodebuild", [
		"-project", "RuvoChecks.xcodeproj", "-scheme", scheme,
		"-destination", "platform=iOS Simulator,id=" + id,
		"-derivedDataPath", join(root, "Derived"),
		"-parallel-testing-enabled", "NO", "-collect-test-diagnostics", "never",
		// 終了処理の待機中にも失敗を検出する。初回の通知サービスの準備には 100 秒まで許す。
		"-test-timeouts-enabled", "YES", "-default-test-execution-time-allowance", "180",
		"-maximum-test-execution-time-allowance", "240",
		"-resultBundlePath", report, ...settings, ...filters, "test",
	], { cwd: root, stdio: "inherit", timeout: 900000, killSignal: "SIGINT" });

	// フィルターが古くなって 0 件で終了しても、検査の成功として扱わない。
	const summary = JSON.parse(execFileSync("xcrun", [
		"xcresulttool", "get", "test-results", "summary", "--path", report,
	], { encoding: "utf8" }));

	assert.equal(summary.totalTestCount, filters.length, "選んだ検査が実行されていません");
	assert.equal(summary.passedTests, filters.length, "成功していない検査があります");
	console.log("確認済み", sample ?? scheme, summary.passedTests, "件");
}

const model = configuration(process.argv[2]);
const root = mkdtempSync(join(tmpdir(), "ruvo-ios-"));

try {
	const apps = prepare(root);
	const id = simulator("create", "Ruvo Test " + process.pid, ...model);

	assert.match(id, /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i);
	console.log("検査専用のシミュレーターを作成しました", id);

	try {
		verify(root, id, apps);
	} finally {
		try {
			simulator("shutdown", id);
		} finally {
			simulator("delete", id);
			console.log("検査専用のシミュレーターを削除しました", id);
		}
	}
} finally {
	rmSync(root, { recursive: true, force: true });
}
