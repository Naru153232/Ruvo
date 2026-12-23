// iOS シミュレーター上の Velix 同梱版を、画面に公開された要素から操作する。
import XCTest

@MainActor
final class VelixTests: XCTestCase {
	/// 検査用アプリに限定し、最初の不一致で操作を中断する。
	private func openSample(_ name: String) -> XCUIApplication {
		continueAfterFailure = false
		let app = XCUIApplication(bundleIdentifier: "dev.velix.verify." + name)
		app.launch()
		addTeardownBlock {
			await MainActor.run { app.terminate() }
		}
		return app
	}

	/// 使用する要素の表示が確定するまで待つ。
	private func visible(_ item: XCUIElement) {
		XCTAssertTrue(item.waitForExistence(timeout: 6))
	}

	/// 同じ操作を縦と横で行い、ホーム画面を挟んでカウンターを維持する。
	func testCounter() {
		let app = openSample("counter")
		let device = XCUIDevice.shared
		defer { device.orientation = .portrait }
		visible(app.staticTexts["0"])
		app.buttons["＋"].tap()
		visible(app.staticTexts["1"])
		device.orientation = .landscapeLeft
		XCTAssertGreaterThan(app.frame.width, app.frame.height)
		app.buttons["＋"].tap()
		visible(app.staticTexts["2"])
		device.orientation = .portrait
		device.press(.home)
		XCTAssertTrue(app.wait(for: .runningBackground, timeout: 6)
			|| app.state == .runningBackgroundSuspended)
		app.activate()
		visible(app.staticTexts["2"])
		app.buttons["−"].tap()
		visible(app.staticTexts["1"])
		app.buttons["リセット"].tap()
		visible(app.staticTexts["0"])
	}

	/// 同時に二本の指を押した記録が残り、離すと触れている数だけがゼロに戻る。
	func testTouches() {
		let app = openSample("touch")
		visible(app.staticTexts["星を結ぶ"])
		visible(app.staticTexts["最大 0 点"])
		let reset = app.buttons["リセット"]
		XCTAssertFalse(reset.isEnabled)
		// アプリ全体は描画面と重なるので、同じ操作領域の見出しを座標の基準にする。
		app.staticTexts["星を結ぶ"].twoFingerTap()
		visible(app.staticTexts["最大 2 点"])
		visible(app.staticTexts["接触中 0 点"])
		reset.tap()
		visible(app.staticTexts["最大 0 点"])
		app.staticTexts["星を結ぶ"].tap()
		visible(app.staticTexts["最大 1 点"])
		visible(app.staticTexts["接触中 0 点"])
	}

	/// 編集用の要素を押してソフトウェアキーボードから文字列を送る。
	func testTyping() {
		let app = openSample("input")
		visible(app.staticTexts["こんにちは"])
		let clear = app.buttons["入力を消す"]
		XCTAssertFalse(clear.isEnabled)
		app.buttons["表示名"].tap()
		visible(app.keyboards.firstMatch)
		let editor = app.textViews["表示名"]
		visible(editor)
		XCTAssertFalse(editor.frame.intersects(clear.frame))
		XCTAssertGreaterThan(editor.frame.height, 0)
		app.typeText("Sora72")
		visible(app.staticTexts["こんにちは、Sora72"])
		clear.tap()
		visible(app.staticTexts["こんにちは"])
		XCTAssertFalse(clear.isEnabled)
	}

	/// 本棚から詳細と編集画面へ進み、キャンセルして元の一覧を表示する。
	func testNavigation() {
		let app = openSample("navigation")
		visible(app.buttons["波の手紙"])
		app.buttons["波の手紙"].tap()
		visible(app.buttons["メモを書く"])
		app.buttons["メモを書く"].tap()
		visible(app.staticTexts["メモを編集"])
		app.buttons["キャンセル"].tap()
		visible(app.buttons["一覧に戻る"])
		app.buttons["一覧に戻る"].tap()
		visible(app.staticTexts["読書ノート"])
		checkNotes(app)
	}

	/// 入力したメモを再起動後に読み出し、削除後の一覧も再起動して確認する。
	private func checkNotes(_ app: XCUIApplication) {
		app.buttons["波の手紙"].tap()
		visible(app.buttons["メモを書く"])
		app.buttons["メモを書く"].tap()
		visible(app.staticTexts["この端末のアプリ内に保存します。"])
		app.buttons["読書メモ"].tap()
		visible(app.keyboards.firstMatch)
		app.typeText("Sea82")
		app.buttons["保存する"].tap()
		visible(app.buttons["メモを修正"])
		visible(app.staticTexts["Sea82"])
		app.terminate()
		app.launch()
		visible(app.buttons["メモ"])
		app.buttons["メモ"].tap()
		visible(app.buttons["波の手紙"])
		app.buttons["波の手紙"].tap()
		visible(app.staticTexts["Sea82"])
		app.buttons["メモを修正"].tap()
		visible(app.buttons["メモを削除"])
		app.buttons["メモを削除"].tap()
		visible(app.buttons["編集に戻る"])
		app.buttons["編集に戻る"].tap()
		visible(app.buttons["メモを削除"])
		app.buttons["メモを削除"].tap()
		visible(app.buttons["削除する"])
		app.buttons["削除する"].tap()
		visible(app.staticTexts["メモはまだありません。"])
		app.terminate()
		app.launch()
		visible(app.buttons["メモ"])
		app.buttons["メモ"].tap()
		visible(app.staticTexts["本を開いて、最初のメモを書きましょう。"])
	}

	/// 設定を変えてプロセスを終了し、再起動時に選択を復元する。
	func testStorage() {
		let app = openSample("preferences")
		visible(app.buttons["初期設定に戻す"])
		app.buttons["初期設定に戻す"].tap()
		visible(app.staticTexts["初期設定に戻しました"])
		app.buttons["ダーク"].tap()
		visible(app.staticTexts["設定を保存しました"])
		app.terminate()
		app.launch()
		visible(app.staticTexts["前回の設定を読み込みました"])
		visible(app.staticTexts["ダーク表示"])
		app.buttons["初期設定に戻す"].tap()
		visible(app.staticTexts["初期設定に戻しました"])
	}

	/// 色の変更を文字列と選択状態で検査する。クリップボードは変更しない。
	func testPalette() {
		let app = openSample("device")
		visible(app.staticTexts["#214E69"])
		app.buttons["茜色"].tap()
		visible(app.staticTexts["#AC3546"])
		visible(app.staticTexts["あかねいろ"])
		XCTAssertFalse(app.buttons["茜色、選択中"].isEnabled)
	}
}
