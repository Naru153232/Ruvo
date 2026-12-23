// 同梱版の公開する UITextInput を、シミュレーター上のテストホストから直接呼ぶ。
import UIKit
import XCTest

@MainActor
class AppTestCase: XCTestCase {
	/// 初回描画や変換後の再描画を待つ間はメインスレッドを UIKit に返す。
	func waitFor(_ label: String) async throws -> NSObject {
		for _ in 0..<100 {
			let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
			for scene in scenes {
				guard let view = scene.keyWindow?.rootViewController?.view,
					let items = view.accessibilityElements as? [NSObject] else { continue }
				if let item = items.first(where: { $0.accessibilityLabel == label }) {
					return item
				}
			}
			try await Task.sleep(nanoseconds: 50_000_000)
		}
		throw NSError(domain: "VelixTests", code: 1, userInfo: [
			NSLocalizedDescriptionKey: "要素が見つかりません " + label,
		])
	}
}

@MainActor
final class InputTests: AppTestCase {
	/// 文字の位置と範囲は UIKit と同じ UTF-16 単位で指定する。
	private func range(_ editor: UITextInput, _ start: Int, _ end: Int) throws -> UITextRange {
		let origin = editor.beginningOfDocument
		let a = try XCTUnwrap(editor.position(from: origin, offset: start))
		let b = try XCTUnwrap(editor.position(from: origin, offset: end))
		return try XCTUnwrap(editor.textRange(from: a, to: b))
	}

	/// 変換中の範囲と確定、絵文字の選択と削除、差し替え後のアプリの表示を確認する。
	func testJapanese() async throws {
		continueAfterFailure = false
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.velix.verify.input")
		let field = try await waitFor("表示名")
		// キーボードの初期化で変換中の範囲が消えるため、表示完了後に操作を始める。
		let shown = expectation(forNotification: UIResponder.keyboardDidShowNotification, object: nil)
		XCTAssertTrue(field.accessibilityActivate())
		await fulfillment(of: [shown], timeout: 8)
		let editor = try await activeInput()
		editor.setMarkedText("さ", selectedRange: NSRange(location: 1, length: 0))
		editor.setMarkedText("さくら", selectedRange: NSRange(location: 1, length: 2))
		let marked = try XCTUnwrap(editor.markedTextRange)
		XCTAssertEqual(editor.text(in: marked), "さくら")
		let selected = try XCTUnwrap(editor.selectedTextRange)
		XCTAssertEqual(editor.text(in: selected), "くら")
		_ = try await waitFor("こんにちは、さくら")
		editor.setMarkedText("桜", selectedRange: NSRange(location: 1, length: 0))
		editor.unmarkText()
		XCTAssertNil(editor.markedTextRange)
		editor.setMarkedText("のはな", selectedRange: NSRange(location: 3, length: 0))
		editor.insertText("🌸")
		XCTAssertNil(editor.markedTextRange)
		_ = try await waitFor("こんにちは、桜🌸")
		editor.selectedTextRange = try range(editor, 1, 3)
		let flower = try XCTUnwrap(editor.selectedTextRange)
		XCTAssertEqual(editor.text(in: flower), "🌸")
		editor.selectedTextRange = try range(editor, 3, 3)
		editor.deleteBackward()
		XCTAssertEqual(editor.text(in: try range(editor, 0, 1)), "桜")
		editor.replace(try range(editor, 0, 1), withText: "桜の丘")
		_ = try await waitFor("こんにちは、桜の丘")
	}

	/// フォーカス後は読み上げ用の代理が実際の編集ビューに切り替わる。
	private func activeInput() async throws -> UITextInput {
		for _ in 0..<80 {
			let item = try await waitFor("表示名")
			if let editor = item as? UITextInput {
				return editor
			}
			try await Task.sleep(nanoseconds: 50_000_000)
		}
		throw NSError(domain: "VelixTests", code: 2)
	}
}
