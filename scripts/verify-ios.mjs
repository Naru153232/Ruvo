/**
 * 新しい iPhone シミュレーターにだけ同梱版と XCTest のランナーを入れる。
 * 指定された端末は同じ機種と OS を選ぶためだけに使い、データを複製しない。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildSample } from "./mobile/build.mjs";

/** 検査専用端末の作成と削除に使う。既存端末を起動・停止しない。 */
function simulator(...args) {
	return execFileSync("xcrun", ["simctl", ...args], {
		encoding: "utf8", timeout: 300000, maxBuffer: 8 * 1024 * 1024,
	}).trim();
}

/** 選択した参照端末か、利用できる新しい iOS の iPhone を使う。 */
function configuration(reference) {
	const { devices } = JSON.parse(simulator("list", "devices", "available", "--json"));
	const versions = Object.keys(devices).filter((runtime) =>
		/\.iOS-(\d+)-/.test(runtime) && Number(runtime.split("-")[1]) >= 17);
	versions.sort((a, b) => b.localeCompare(a, "en", { numeric: true }));
	for (const runtime of versions) {
		const match = devices[runtime].find((device) =>
			device.deviceTypeIdentifier?.includes(".iPhone-") && (!reference || reference === device.udid));
		if (match) return [match.deviceTypeIdentifier, runtime];
	}
	throw Error("iOS 17 以降の iPhone シミュレーターを準備してください");
}

const cases = {
	counter: "testCounter", input: "testTyping", touch: "testTouches",
	navigation: "testNavigation", device: "testPalette", preferences: "testStorage",
	notifications: "testNotifications", denied: "testDenial",
};
const selected = process.argv.length > 3 ? process.argv.slice(3) : Object.keys(cases);
assert(selected.every((name) => Object.hasOwn(cases, name)), "サンプルの名前を確認してください");
const names = [...new Set(selected)];

/** コードと設定だけを一時フォルダに移し、テスト専用プロジェクトを作る。 */
function prepare(root) {
	cpSync("scripts/mobile/ios", root, { recursive: true });
	execFileSync("xcodegen", ["generate"], { cwd: root, stdio: "inherit" });
	return names.map((name) => buildSample(root, "ios", name, "dev.velix.verify." + name));
}

/** 選択されたアプリを入れ、同じ端末を使って一つずつ操作する。 */
function verify(root, id, apps) {
	simulator("bootstatus", id, "-b");
	for (const app of apps) simulator("install", id, app);
	test(root, id, "VelixUI", names.map((name) => "-only-testing:VelixUI/VelixTests/" + cases[name]));
	if (names.includes("input")) test(root, id, "VelixIME", []);
}

/** 通常の画面操作を先に検査し、入力があるときだけテストホストを用意する。 */
function test(root, id, scheme, filters) {
	execFileSync("xcodebuild", [
		"-project", "VelixChecks.xcodeproj", "-scheme", scheme,
		"-destination", "platform=iOS Simulator,id=" + id,
		"-derivedDataPath", join(root, "Derived"),
		"-parallel-testing-enabled", "NO", "-collect-test-diagnostics", "never",
		...filters, "test",
	], { cwd: root, stdio: "inherit" });
}

const model = configuration(process.argv[2]);
const root = mkdtempSync(join(tmpdir(), "velix-ios-"));
try {
	const apps = prepare(root);
	const id = simulator("create", "Velix Test " + process.pid, ...model);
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
