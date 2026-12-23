// 読書ノートの支援技術用の要素を直接操作し、非表示の画面からの誤操作も調べる。
import UIKit
import XCTest

@MainActor
final class NavigationTests: AppTestCase {
	/// タブの先頭、モーダル、詳細、破棄した画面の順に「閉じる」への応答を確認する。
	func testEscape() async throws {
		continueAfterFailure = false
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.velix.verify.navigation")
		let book = try await waitFor("波の手紙")
		XCTAssertFalse(book.accessibilityPerformEscape())
		XCTAssertTrue(book.accessibilityActivate())
		let write = try await waitFor("メモを書く")
		XCTAssertFalse(book.accessibilityPerformEscape())
		XCTAssertTrue(write.accessibilityActivate())
		let title = try await waitFor("メモを編集")
		XCTAssertFalse(write.accessibilityPerformEscape())
		XCTAssertTrue(title.accessibilityPerformEscape())
		let detail = try await waitFor("一覧に戻る")
		XCTAssertFalse(title.accessibilityPerformEscape())
		XCTAssertTrue(detail.accessibilityPerformEscape())
		let library = try await waitFor("読書ノート")
		XCTAssertFalse(detail.accessibilityPerformEscape())
		XCTAssertFalse(library.accessibilityPerformEscape())
	}
}
