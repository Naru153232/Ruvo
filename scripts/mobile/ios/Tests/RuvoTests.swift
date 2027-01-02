// iOS シミュレーター上の Ruvo 同梱版を、画面に公開された要素から操作する。
import UserNotifications
import XCTest

@MainActor
final class RuvoTests: XCTestCase {
	/// 検査用アプリに限定し、最初の不一致で操作を中断する。
	private func openSample(_ name: String) -> XCUIApplication {
		continueAfterFailure = false
		if name == "notifications" || name == "denied" {
			waitForNotifications()
		}
		let app = XCUIApplication(bundleIdentifier: "dev.ruvo.verify." + name)
		app.launch()
		addTeardownBlock {
			await MainActor.run { app.terminate() }
		}
		return app
	}

	/// 新規端末の起動直後は通知サービスの準備に時間がかかる。許可を求めずランナー自身で照会する。
	private func waitForNotifications() {
		#if targetEnvironment(simulator)
		let ready = expectation(description: "検査用端末の通知サービスが照会に応答する")
		UNUserNotificationCenter.current().getNotificationSettings { _ in ready.fulfill() }
		wait(for: [ready], timeout: 100)
		#else
		XCTFail("検査用シミュレーターが必要です")
		#endif
	}

	/// 使用する要素の表示が確定するまで待つ。
	private func visible(_ item: XCUIElement) {
		XCTAssertTrue(item.waitForExistence(timeout: 6))
	}

	/// タブの管理者がいる描画面をシートへ移し、閉じた後も同じ画面を操作できる。
	func testSheetWithTabs() {
		let app = openSample("overlays")
		visible(app.buttons["タブを表示"])
		app.buttons["タブを表示"].tap()
		for _ in 0..<2 {
			visible(app.buttons["詳細を開く"])
			app.buttons["詳細を開く"].tap()
			visible(app.buttons["中から閉じる"])
			app.buttons["中から閉じる"].tap()
			visible(app.staticTexts["内側で閉じた"])
		}
	}

	/// 実際の指の代わりに、パネル内で操作してから背景を押す。固定した画面では内側でだけ閉じる。
	func testOverlays() {
		let app = openSample("overlays")
		let center = CGVector(dx: 0.5, dy: 0.5)

		for (index, name) in ["確認", "左", "右", "固定"].enumerated() {
			let open = app.buttons[name + "を開く"]

			visible(open)
			open.tap()
			let add = app.buttons["加算"]

			visible(add)
			add.coordinate(withNormalizedOffset: center).tap()
			visible(app.staticTexts["合計\(index + 1)"])
			let outside = CGVector(dx: name == "左" ? 0.95 : 0.05, dy: 0.8)

			app.coordinate(withNormalizedOffset: outside).tap()

			if name == "固定" {
				let close = app.buttons["中から閉じる"]

				visible(close)
				close.coordinate(withNormalizedOffset: center).tap()
			}

			visible(app.staticTexts[name == "固定" ? "内側で閉じた" : "外側で閉じた"])
			let gone = XCTNSPredicateExpectation(predicate: NSPredicate(format: "exists == false"), object: add)
			wait(for: [gone], timeout: 3)
		}
	}

	/// このテストで作った通知サンプルの確認画面を、専用シミュレーターで一度だけ操作する。
	private func decide(_ app: XCUIApplication, allow: Bool) {
		#if targetEnvironment(simulator)
		visible(app.staticTexts["お茶の時間"])
		// 初回起動中に OS の照会が期限を過ぎたときは、案内を確認して一度だけ再照会する。
		let states = app.staticTexts.matching(NSPredicate(format: "label IN %@", ["未設定", "未確認"]))
		XCTAssertTrue(states.firstMatch.waitForExistence(timeout: 12))
		if app.staticTexts["未確認"].exists {
			visible(app.staticTexts["処理できませんでした。再確認してください"])
			XCTAssertFalse(app.buttons["通知の許可を求める"].exists)
			XCTAssertFalse(app.buttons["通知を送る"].exists)
			app.buttons["設定を再確認"].tap()
		}
		XCTAssertTrue(app.staticTexts["未設定"].waitForExistence(timeout: 10))
		app.buttons["設定を再確認"].tap()
		visible(app.buttons["通知の許可を求める"])
		app.buttons["通知の許可を求める"].tap()
		let system = XCUIApplication(bundleIdentifier: "com.apple.springboard")
		let alert = system.alerts.firstMatch
		visible(alert)
		let message = ([alert.label] + alert.staticTexts.allElementsBoundByIndex.map(\.label))
			.joined(separator: " ")
		XCTAssertTrue(message.contains("RuvoTeaTest"))
		XCTAssertTrue(message.contains("通知") || message.localizedCaseInsensitiveContains("notification"))
		let names = allow ? ["Allow", "許可"] : ["Don’t Allow", "Don't Allow", "許可しない"]
		let answer = alert.buttons.matching(NSPredicate(format: "label IN %@", names))
		XCTAssertEqual(answer.count, 1)
		answer.element.tap()
		#else
		XCTFail("検査用シミュレーターが必要です")
		#endif
	}

	/// 許可後に投稿の操作を分け、OS が受け付けたことと再起動後の許可を確認する。
	func testNotifications() {
		let app = openSample("notifications")
		decide(app, allow: true)
		visible(app.staticTexts["オン"])
		visible(app.staticTexts["この端末に今すぐ一件だけ送ります"])
		app.buttons["通知を送る"].tap()
		visible(app.staticTexts["通知を送信しました"])
		app.terminate()
		app.launch()
		visible(app.staticTexts["オン"])
	}

	/// 別の検査用アプリで拒否し、設定を調べても再度の申請や投稿を行わないことを確認する。
	func testDenial() {
		let app = openSample("denied")
		decide(app, allow: false)
		visible(app.staticTexts["オフ"])
		app.buttons["設定を再確認"].tap()
		visible(app.staticTexts["オフ"])
		XCTAssertFalse(app.buttons["通知の許可を求める"].exists)
		XCTAssertFalse(app.buttons["通知を送る"].exists)
		app.terminate()
		app.launch()
		visible(app.staticTexts["オフ"])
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

	/// 暦を指で横に払う間の描画の間隔と、外側を指で引いた後の輪の値を調べる。
	///
	/// 指を動かしている間の輪の揺れは XCUITest からは読めない。DateTests は操作なしの送りで調べる。
	func testDateGestures() throws {
		let app = openSample("dates")
		let anchor = app.staticTexts["暦の上端"]
		visible(anchor)
		// 月送りの途中に補助機能で暦の各要素を探し直さないよう、開始点を先に取得する。
		let frame = anchor.frame
		let origin = app.coordinate(withNormalizedOffset: .zero)
		let right = origin.withOffset(CGVector(dx: frame.minX + 280, dy: frame.minY + 200))
		let left = origin.withOffset(CGVector(dx: frame.minX + 40, dy: frame.minY + 200))

		app.buttons["計測開始"].tap()
		visible(app.staticTexts["計測中"])

		for (start, end) in [(right, left), (right, left), (left, right)] {
			start.press(forDuration: 0.05, thenDragTo: end, withVelocity: .fast,
				thenHoldForDuration: 0)
		}

		let result = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH %@", "計測結果"))
			.firstMatch
		XCTAssertTrue(result.waitForExistence(timeout: 20))
		// しきい値はシミュレーターで校正していない仮の値。
		let numbers = result.label.split(whereSeparator: { !$0.isNumber }).compactMap { Int($0) }
		XCTAssertEqual(numbers.count, 2, result.label)
		XCTAssertLessThan(numbers.first ?? .max, 150, result.label)
		XCTAssertLessThanOrEqual(numbers.last ?? .max, 3, result.label)

		app.buttons["輪と外側"].tap()
		visible(app.staticTexts["輪の値 項目10"])
		let top = app.staticTexts["外側の上端"]
		visible(top)
		// 輪より上の余白を引く。
		let upper = top.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: 100, dy: 40))
		let lower = upper.withOffset(CGVector(dx: 0, dy: 150))

		for _ in 0..<3 {
			// 慣性で輪が指の開始位置まで来ないように、止めてから離す。
			lower.press(forDuration: 0.05, thenDragTo: upper, withVelocity: .slow,
				thenHoldForDuration: 0.2)
			upper.press(forDuration: 0.05, thenDragTo: lower, withVelocity: .slow,
				thenHoldForDuration: 0.2)
		}

		XCTAssertTrue(app.staticTexts["輪の値 項目10"].exists)
	}

	/// 吹き出しの内外と、通知の文字が重なるボタンを、実際の位置で押す。
	func testGlass() {
		let app = openSample("glass")
		let center = CGVector(dx: 0.5, dy: 0.5)
		let open = app.buttons["面を開く"]
		let close = app.buttons["面を閉じる"]

		visible(open)
		open.tap()
		visible(close)
		close.coordinate(withNormalizedOffset: center).tap()
		visible(app.staticTexts["内側を押した"])

		open.tap()
		visible(close)
		app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.7)).tap()
		visible(app.staticTexts["外側を押した"])

		app.buttons["通知する"].tap()
		let message = app.staticTexts["保存しました"]
		visible(message)
		message.coordinate(withNormalizedOffset: center).tap()
		visible(app.staticTexts["背面を押した"])
		XCTAssertTrue(message.exists)
		app.buttons["通知を消す"].tap()
	}

	/// 複数列を回して外側で確定し、再度開いても値が残る。
	func testPopoverWheels() {
		let app = openSample("menus")
		let button = app.buttons["数量を選択"]
		visible(button)
		button.tap()
		let first = app.pickerWheels.element(boundBy: 0)
		let second = app.pickerWheels.element(boundBy: 1)
		visible(second)
		first.adjust(toPickerWheelValue: "14個")
		second.adjust(toPickerWheelValue: "4組")
		app.coordinate(withNormalizedOffset: CGVector(dx: 0.1, dy: 0.12)).tap()
		visible(app.staticTexts["14 × 4"])
		button.tap()
		visible(second)
		XCTAssertEqual(first.value as? String, "14個")
		XCTAssertEqual(second.value as? String, "4組")
	}

	/// 通常のメニューはボタンの下に出し、標準のものはボタンから選択と中止を行う。
	func testMenus() {
		let app = openSample("menus")
		let center = CGVector(dx: 0.5, dy: 0.5)
		let remove = app.buttons["消す"]
		visible(remove)
		remove.coordinate(withNormalizedOffset: center).press(forDuration: 0.2)
		visible(app.staticTexts["消した"])

		let button = app.buttons["開く"]
		let bottom = button.frame.maxY
		button.tap()
		let sort = app.buttons["並べ替える"]
		visible(sort)
		XCTAssertGreaterThan(sort.frame.minY, bottom)
		sort.tap()
		visible(app.staticTexts["並べ替えた"])

		let picker = app.buttons["項目を選択"]
		let add = app.buttons["項目を追加"].firstMatch
		visible(picker)
		let edge = picker.frame.maxY
		picker.tap()
		visible(add)
		XCTAssertFalse(app.keyboards.firstMatch.exists)
		XCTAssertGreaterThan(add.frame.minY, edge)
		app.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.8)).tap()
		XCTAssertTrue(add.waitForNonExistence(timeout: 3))
		picker.tap()
		visible(add)
		add.tap()
		visible(app.staticTexts["追加した"])

		let trigger = app.buttons["操作"]
		let action = app.buttons["保存する"].firstMatch
		visible(trigger)
		trigger.coordinate(withNormalizedOffset: center).tap()
		visible(action)
		XCTAssertFalse(app.keyboards.firstMatch.exists)
		action.tap()
		visible(app.staticTexts["保存した"])
		trigger.coordinate(withNormalizedOffset: center).tap()
		visible(action)
		XCTAssertFalse(app.keyboards.firstMatch.exists)
		app.coordinate(withNormalizedOffset: CGVector(dx: 0.1, dy: 0.53)).tap()
		visible(app.staticTexts["標準を閉じた"])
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
		checkBack(app)
		checkNotes(app)
	}

	/// 短いスワイプと中央からの移動を区別し、左端からの移動一回で一画面だけ戻す。
	private func checkBack(_ app: XCUIApplication) {
		/// 指を離す前に静止させ、移動速度ではなく距離で確定する操作を作る。
		func drag(_ start: CGFloat, _ end: CGFloat) {
			let from = app.coordinate(withNormalizedOffset: CGVector(dx: start, dy: 0.48))
			let to = app.coordinate(withNormalizedOffset: CGVector(dx: end, dy: 0.48))
			from.press(forDuration: 0.08, thenDragTo: to, withVelocity: .slow, thenHoldForDuration: 0.3)
		}
		drag(0.004, 0.68)
		visible(app.buttons["波の手紙"])
		app.buttons["波の手紙"].tap()
		visible(app.buttons["メモを書く"])
		drag(0.24, 0.86)
		visible(app.buttons["メモを書く"])
		drag(0.004, 0.13)
		visible(app.buttons["メモを書く"])
		app.buttons["メモを書く"].tap()
		visible(app.staticTexts["メモを編集"])
		drag(0.004, 0.72)
		visible(app.buttons["メモを書く"])
		drag(0.004, 0.72)
		visible(app.staticTexts["読書ノート"])
		XCTAssertFalse(app.buttons["一覧に戻る"].exists)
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
		// 画面履歴も保存されるので、再起動後は読んでいた本に戻る。
		visible(app.staticTexts["Sea82"])
		app.buttons["一覧に戻る"].tap()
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
		visible(app.staticTexts["メモはまだありません。"])
		app.buttons["一覧に戻る"].tap()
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

	/// 撮影を依頼する。カメラのある端末では許可の確認が、ない端末では写真選択が開く。
	func testCamera() {
		let app = openSample("camera")
		visible(app.staticTexts["旅の一枚"])
		XCTAssertFalse(app.alerts.firstMatch.exists)
		visible(app.buttons["写真を撮る"])
		app.buttons["写真を撮る"].tap()
		let system = XCUIApplication(bundleIdentifier: "com.apple.springboard")
		let permission = system.alerts.firstMatch
		let close = app.buttons.matching(NSPredicate(format: "label IN %@", ["キャンセル", "Cancel"]))

		for _ in 0..<20 where !permission.exists && !close.firstMatch.exists {
			_ = permission.waitForExistence(timeout: 0.5)
		}

		if permission.exists {
			checkCapture(app)
		} else {
			checkPicker(app, close.firstMatch)
		}
	}

	/// 利用目的の文を外した複製は、カメラのない端末と同じく OS の写真選択を開く。
	func testPhotoPicker() {
		let app = openSample("picker")
		visible(app.staticTexts["旅の一枚"])
		visible(app.buttons["写真を撮る"])
		app.buttons["写真を撮る"].tap()
		let close = app.buttons.matching(
			NSPredicate(format: "label IN %@", ["キャンセル", "Cancel", "閉じる", "Close"]))
		checkPicker(app, close.firstMatch)
	}

	/// 表示中のカメラの許可の確認に答える。OS の版で識別子が違うので、表示名で選ぶ。
	private func answerCamera(allow: Bool) {
		let system = XCUIApplication(bundleIdentifier: "com.apple.springboard")
		let alert = system.alerts.firstMatch
		visible(alert)
		let names = allow ? ["Allow", "許可"] : ["Don’t Allow", "Don't Allow", "許可しない"]
		alert.buttons.matching(NSPredicate(format: "label IN %@", names)).firstMatch.tap()
	}

	/// 拒否、許可、取り消し、撮影した写真の表示と消去を確かめる。
	private func checkCapture(_ app: XCUIApplication) {
		answerCamera(allow: false)
		visible(app.staticTexts["操作が許可されませんでした"])
		// 拒否した後は OS が確認を出さないので、もう一度押しても同じ結果になる。
		app.buttons["写真を撮る"].tap()
		visible(app.staticTexts["操作が許可されませんでした"])

		app.terminate()
		app.resetAuthorizationStatus(for: .camera)
		app.launch()
		visible(app.buttons["写真を撮る"])
		app.buttons["写真を撮る"].tap()
		answerCamera(allow: true)
		// 閉じるボタンの識別子は OS の版で違う。
		let dismiss = app.buttons.matching(NSPredicate(format: "identifier IN %@",
			["DismissButton", "DismissImagePickerButton"])).firstMatch
		XCTAssertTrue(dismiss.waitForExistence(timeout: 20))
		dismiss.tap()
		visible(app.staticTexts["操作を中止しました"])

		app.buttons["写真を撮る"].tap()
		let shutter = app.buttons["PhotoCapture"]
		XCTAssertTrue(shutter.waitForExistence(timeout: 20))
		shutter.tap()
		let use = app.buttons.matching(NSPredicate(format: "label IN %@", ["写真を使用", "Use Photo"]))
		XCTAssertTrue(use.firstMatch.waitForExistence(timeout: 20),
			"シャッターの後に確認画面が出ません。iOS 26.5 と 27.2 のシミュレーターは写真を返しません")
		use.firstMatch.tap()
		visible(app.buttons["プレビューを消す"])
		visible(app.staticTexts["プレビュー"])
		app.buttons["プレビューを消す"].tap()
		visible(app.staticTexts["夕暮れの岬"])
		visible(app.buttons["写真を撮る"])
	}

	/// 写真選択の取り消しと、合成画像の受け取りを検査する。
	/// 検査専用の端末に入れた 1280 × 640 の画像が、長辺 640 に縮小されて届くまで選び直す。
	private func checkPicker(_ app: XCUIApplication, _ close: XCUIElement) {
		visible(close)
		close.tap()
		visible(app.staticTexts["操作を中止しました"])

		let photos = app.images.matching(
			NSPredicate(format: "label BEGINSWITH '写真' OR label BEGINSWITH 'Photo'"))
		let size = app.staticTexts["640 × 320"]
		var index = 0

		repeat {
			app.buttons[index == 0 ? "写真を撮る" : "撮り直す"].tap()
			visible(photos.firstMatch)
			// 追加した画像は新しい順の先頭か、古い順の末尾にある。
			let count = photos.count
			let position = index % 2 == 0 ? index / 2 : count - 1 - index / 2

			// 写真選択は別プロセスの画面で、26.5 では要素が押せないと判定されるため、中央の座標を押す。
			photos.element(boundBy: position)
				.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
			visible(app.buttons["プレビューを消す"])
			index += 1

			if index >= count {
				break
			}
			// 前の写真の表示が残るため、新しい大きさに変わるのを待つ。
		} while !size.waitForExistence(timeout: 3)

		visible(size)
		app.buttons["プレビューを消す"].tap()
		visible(app.staticTexts["夕暮れの岬"])
		visible(app.buttons["写真を撮る"])
	}

	/// ボタンを押し、結果の文字が出ることを確かめる。
	private func press(_ app: XCUIApplication, _ button: String, _ result: String) {
		app.buttons[button].tap()
		visible(app.staticTexts[result])
	}

	/// 同梱版で架空の値を保存し、再起動後の読み出しと削除を確かめる。
	func testSecrets() {
		let app = openSample("secrets")
		visible(app.staticTexts["使えます"])
		press(app, "削除する", "削除しました")
		press(app, "読み出す", "値はありません")
		press(app, "保存する", "保存しました")
		press(app, "読み出す", "値が一致しました")
		app.terminate()
		app.launch()
		press(app, "読み出す", "値が一致しました")
		press(app, "削除する", "削除しました")
		press(app, "読み出す", "値はありません")
	}

	/// CLI が起動した開発版を前面に出す。起動し直すと接続先が失われる。
	private func openDevelopment() -> XCUIApplication {
		continueAfterFailure = false
		let app = XCUIApplication(bundleIdentifier: "dev.ruvo.shell")
		XCTAssertTrue(app.wait(for: .runningForeground, timeout: 150)
			|| app.wait(for: .runningBackground, timeout: 5))
		app.activate()
		XCTAssertTrue(app.staticTexts["使えます"].waitForExistence(timeout: 60))
		return app
	}

	/// 開発版で架空の値を保存して読み出す。
	func testSecretsDevelopmentSave() {
		let app = openDevelopment()
		press(app, "削除する", "削除しました")
		press(app, "読み出す", "値はありません")
		press(app, "保存する", "保存しました")
		press(app, "読み出す", "値が一致しました")
	}

	/// 開発版を起動し直した後も値が残ることを確かめ、削除する。
	func testSecretsDevelopmentRemain() {
		let app = openDevelopment()
		press(app, "読み出す", "値が一致しました")
		press(app, "削除する", "削除しました")
		press(app, "読み出す", "値はありません")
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
