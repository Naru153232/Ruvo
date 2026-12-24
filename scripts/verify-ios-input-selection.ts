/**
 * iOS の入力欄で、長押しの選択と、切り取り、貼り付けのメニューを新しい検査専用のシミュレーターで調べる。
 *
 * 使い方: node --experimental-strip-types scripts/verify-ios-input-selection.ts [velix の場所]
 * 必要なもの: Xcode、xcodegen、iOS 17 以降の iPhone シミュレーター
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

/** simctl の一覧のうち、端末の選択に使う項目。 */
type Device = { deviceTypeIdentifier?: string };

const cli = resolve(process.argv[2] ?? "target/release/velix");
const appId = "dev.velix.verify.selection";

/** 入力欄と、その値を写した文字。 */
const source = `/** 入力欄の選択の検査に使う画面。 */
import { Input, Text, View, state } from "velix";

const note = state("sea wind");

export default function App() {
	return (
		<View style={{ padding: 40 }}>
			<Input aria-label="メモ" value={note.value} onChange={(event) => (note.value = event.value)} />
			<Text>{"値 " + note.value}</Text>
		</View>
	);
}
`;

/** 単語を選んで切り取り、同じ欄に貼り付ける。 */
const test = `// 入力欄の長押しで出るメニューを、OS の表示名で探して押す。
import XCTest

@MainActor
final class SelectionTests: XCTestCase {
	/// 日本語と英語の表示名のどちらかでメニューの項目を返す。
	private func item(_ app: XCUIApplication, _ names: [String]) -> XCUIElement {
		app.menuItems.matching(NSPredicate(format: "label IN %@", names)).firstMatch
	}

	/// 単語の切り取りで値が変わり、貼り付けで元に戻る。
	func testCutAndPaste() {
		continueAfterFailure = false
		let app = XCUIApplication(bundleIdentifier: "${appId}")
		app.launch()
		XCTAssertTrue(app.staticTexts["値 sea wind"].waitForExistence(timeout: 10))
		let field = app.descendants(matching: .any)["メモ"]
		field.coordinate(withNormalizedOffset: CGVector(dx: 0.08, dy: 0.5)).press(forDuration: 0.8)
		let cut = item(app, ["切り取り", "Cut"])
		XCTAssertTrue(cut.waitForExistence(timeout: 4))
		XCTAssertTrue(item(app, ["コピー", "Copy"]).exists)
		cut.tap()
		XCTAssertTrue(app.staticTexts["値  wind"].waitForExistence(timeout: 4))
		field.coordinate(withNormalizedOffset: CGVector(dx: 0.02, dy: 0.5)).press(forDuration: 0.8)
		let paste = item(app, ["ペースト", "貼り付け", "Paste"])
		XCTAssertTrue(paste.waitForExistence(timeout: 4))
		paste.tap()
		// 初めての貼り付けでは OS が許可を求めることがある。
		let allow = XCUIApplication(bundleIdentifier: "com.apple.springboard").buttons
			.matching(NSPredicate(format: "label IN %@", ["ペーストを許可", "Allow Paste"])).firstMatch
		if allow.waitForExistence(timeout: 2) {
			allow.tap()
		}
		XCTAssertTrue(app.staticTexts["値 sea wind"].waitForExistence(timeout: 4))
		app.terminate()
	}
}
`;

const project = `name: SelectionChecks
options:
  deploymentTarget:
    iOS: "17.0"
targets:
  Selection:
    type: bundle.ui-testing
    platform: iOS
    sources: [Tests]
    settings:
      base:
        PRODUCT_BUNDLE_IDENTIFIER: ${appId}.tests
        GENERATE_INFOPLIST_FILE: YES
        SWIFT_VERSION: "5.0"
schemes:
  Selection:
    build:
      targets:
        Selection: [test]
    test:
      targets: [Selection]
`;

/** 外部コマンドを実行し、標準出力を返す。 */
function run(command: string, args: string[], cwd?: string): string {
	return execFileSync(command, args, { cwd, encoding: "utf8", timeout: 900000 }).trim();
}

/** iOS 17 以降で使える、新しい iPhone の機種と OS を返す。 */
function configuration(): [string, string] {
	const list = run("xcrun", ["simctl", "list", "devices", "available", "--json"]);
	const { devices }: { devices: Record<string, Device[]> } = JSON.parse(list);
	const versions = Object.keys(devices).filter((runtime) =>
		Number(/\.iOS-(\d+)-/.exec(runtime)?.[1] ?? 0) >= 17);

	versions.sort((a, b) => b.localeCompare(a, "en", { numeric: true }));

	for (const runtime of versions) {
		const match = devices[runtime].find((device) =>
			device.deviceTypeIdentifier?.includes(".iPhone-"));

		if (match) {
			return [match.deviceTypeIdentifier!, runtime];
		}
	}

	throw Error("iOS 17 以降の iPhone シミュレーターを準備してください");
}

/** 一時フォルダに、同梱版のアプリと XCTest のプロジェクトを作る。アプリの場所を返す。 */
function prepare(root: string): string {
	const app = join(root, "app");

	run(cli, ["create", app]);
	writeFileSync(join(app, "src/App.tsx"), source);
	writeFileSync(join(app, "velix.config.ts"),
		"/** 入力欄の選択の検査だけに使う一時アプリ。 */\n" +
		`export default { appId: "${appId}" };\n`);
	run(cli, ["build", "ios", "--root", app]);

	mkdirSync(join(root, "Tests"));
	writeFileSync(join(root, "Tests/SelectionTests.swift"), test);
	writeFileSync(join(root, "project.yml"), project);
	run("xcodegen", ["generate"], root);

	return join(app, "dist/ios/Velix.app");
}

const model = configuration();
const root = mkdtempSync(join(tmpdir(), "velix-selection-"));

try {
	const app = prepare(root);
	const id = run("xcrun", ["simctl", "create", "Velix Selection " + process.pid, ...model]);

	assert.match(id, /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i);

	try {
		run("xcrun", ["simctl", "bootstatus", id, "-b"]);
		run("xcrun", ["simctl", "install", id, app]);
		run("xcodebuild", [
			"-project", "SelectionChecks.xcodeproj", "-scheme", "Selection",
			"-destination", "platform=iOS Simulator,id=" + id,
			"-derivedDataPath", join(root, "Derived"),
			"-only-testing:Selection/SelectionTests/testCutAndPaste", "test",
		], root);
		console.log("入力欄の選択とメニューの検査に成功しました");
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
