/**
 * iPad のトラックパッドでのスクロールを、新しい検査専用のシミュレーターで調べる。
 *
 * 使い方: node --experimental-strip-types scripts/verify-ios-trackpad.ts [velix の場所]
 * 必要なもの: Xcode、xcodegen、iOS 17 以降の iPad シミュレーター
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

/** simctl の一覧のうち、端末の選択に使う項目。 */
type Device = { deviceTypeIdentifier?: string };

const cli = resolve(process.argv[2] ?? "target/release/velix");
const appId = "dev.velix.verify.trackpad";

/** 行を押せる長い一覧。位置を文字で表示する。 */
const source = `/** トラックパッドの検査に使う一覧。 */
import { ScrollView, Text, View, state } from "velix";

const top = state(0);

export default function App() {
	return (
		<View style={{ height: "100%" }}>
			<Text>{"位置 " + Math.round(top.value)}</Text>
			<ScrollView
				style={{ flexGrow: 1, height: 0 }}
				onScroll={(event) => (top.value = event.top)}
			>
				{Array.from({ length: 200 }, (_, index) => (
					<Text key={index} style={{ height: 40 }}>{"行 " + index}</Text>
				))}
			</ScrollView>
		</View>
	);
}
`;

/** 位置の文字を読みながら、ポインターの位置でスクロールする。 */
const test = `// iPad のポインターで一覧を動かし、表示した位置を読む。
import XCTest

@MainActor
final class TrackpadTests: XCTestCase {
	/// 表示中の位置を返す。
	private func position(_ app: XCUIApplication) -> Int {
		let label = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH '位置 '")).firstMatch
		return Int(label.label.dropFirst(3)) ?? -1
	}

	/// 下へ動き、止まった後に位置が変わらず、先頭より前では 0 に留まる。
	func testScroll() {
		continueAfterFailure = false
		let app = XCUIApplication(bundleIdentifier: "${appId}")
		app.launch()
		XCTAssertTrue(app.staticTexts["位置 0"].waitForExistence(timeout: 10))
		let center = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
		center.scroll(byDeltaX: 0, deltaY: -600)
		sleep(3)
		let stopped = position(app)
		XCTAssertGreaterThan(stopped, 300)
		sleep(1)
		XCTAssertEqual(position(app), stopped)
		center.scroll(byDeltaX: 0, deltaY: 5000)
		XCTAssertTrue(app.staticTexts["位置 0"].waitForExistence(timeout: 6))
		app.terminate()
	}
}
`;

const project = `name: TrackpadChecks
options:
  deploymentTarget:
    iOS: "17.0"
targets:
  Trackpad:
    type: bundle.ui-testing
    platform: iOS
    sources: [Tests]
    settings:
      base:
        PRODUCT_BUNDLE_IDENTIFIER: ${appId}.tests
        GENERATE_INFOPLIST_FILE: YES
        SWIFT_VERSION: "5.0"
        TARGETED_DEVICE_FAMILY: "2"
schemes:
  Trackpad:
    build:
      targets:
        Trackpad: [test]
    test:
      targets: [Trackpad]
`;

/** 外部コマンドを実行し、標準出力を返す。 */
function run(command: string, args: string[], cwd?: string): string {
	return execFileSync(command, args, { cwd, encoding: "utf8", timeout: 900000 }).trim();
}

/** iOS 17 以降で使える、新しい iPad の機種と OS を返す。 */
function configuration(): [string, string] {
	const list = run("xcrun", ["simctl", "list", "devices", "available", "--json"]);
	const { devices }: { devices: Record<string, Device[]> } = JSON.parse(list);
	const versions = Object.keys(devices).filter((runtime) =>
		/\.iOS-(\d+)-/.test(runtime) && Number(/\.iOS-(\d+)-/.exec(runtime)![1]) >= 17);

	versions.sort((a, b) => b.localeCompare(a, "en", { numeric: true }));

	for (const runtime of versions) {
		const match = devices[runtime].find((device) =>
			device.deviceTypeIdentifier?.includes(".iPad-"));

		if (match) {
			return [match.deviceTypeIdentifier!, runtime];
		}
	}

	throw Error("iOS 17 以降の iPad シミュレーターを準備してください");
}

/** 一時フォルダに、同梱版のアプリと XCTest のプロジェクトを作る。アプリの場所を返す。 */
function prepare(root: string): string {
	const app = join(root, "app");

	run(cli, ["create", app]);
	writeFileSync(join(app, "src/App.tsx"), source);
	writeFileSync(join(app, "velix.config.ts"),
		"/** トラックパッドの検査だけに使う一時アプリ。 */\n" +
		`export default { appId: "${appId}" };\n`);
	run(cli, ["build", "ios", "--root", app]);

	mkdirSync(join(root, "Tests"));
	writeFileSync(join(root, "Tests/TrackpadTests.swift"), test);
	writeFileSync(join(root, "project.yml"), project);
	run("xcodegen", ["generate"], root);

	return join(app, "dist/ios/Velix.app");
}

const model = configuration();
const root = mkdtempSync(join(tmpdir(), "velix-trackpad-"));

try {
	const app = prepare(root);
	const id = run("xcrun", ["simctl", "create", "Velix Trackpad " + process.pid, ...model]);

	assert.match(id, /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i);

	try {
		run("xcrun", ["simctl", "bootstatus", id, "-b"]);
		run("xcrun", ["simctl", "install", id, app]);
		run("xcodebuild", [
			"-project", "TrackpadChecks.xcodeproj", "-scheme", "Trackpad",
			"-destination", "platform=iOS Simulator,id=" + id,
			"-derivedDataPath", join(root, "Derived"),
			"-only-testing:Trackpad/TrackpadTests/testScroll", "test",
		], root);
		console.log("iPad のトラックパッドの検査に成功しました");
	} finally {
		// 起動に失敗した端末も削除できるように、停止の失敗では中断しない。
		try {
			run("xcrun", ["simctl", "shutdown", id]);
		} catch {
			console.warn("検査専用のシミュレーターは停止していました");
		}

		run("xcrun", ["simctl", "delete", id]);
	}
} finally {
	rmSync(root, { recursive: true, force: true });
}
