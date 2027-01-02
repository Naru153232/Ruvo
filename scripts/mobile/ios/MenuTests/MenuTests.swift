// ガラスボタンの切り抜きと、配置した UIButton に付けた標準メニューを実物で確認する。
import UIKit
import XCTest

@MainActor
final class MenuTests: AppTestCase {
	/// ボタンの子は UIKit が管理する内部表示なので探索しない。
	private func buttons(in root: UIView) -> [UIButton] {
		if let button = root as? UIButton {
			return [button]
		}

		return root.subviews.flatMap { buttons(in: $0) }
	}

	/// ボタンを押す間も影を切らず、見切れたボタンは切り抜く。メニューの項目の順と状態も調べる。
	func testSystemButtons() async throws {
		continueAfterFailure = false
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.ruvo.verify.menus")
		let item = try await waitFor("消す")
		let proxy = try XCTUnwrap(item as? UIAccessibilityElement)
		let root = try XCTUnwrap(proxy.accessibilityContainer as? UIView)
		let found = buttons(in: root)

		for title in ["消す", "確定", "戻る", "一部", "操作"] {
			let button = try XCTUnwrap(found.first { $0.configuration?.title == title }, title)
			let clip = try XCTUnwrap(button.superview)
			XCTAssertFalse(clip.isHidden, title)
			XCTAssertEqual(clip.clipsToBounds, title == "一部", title)
			button.isHighlighted = true
			button.layoutIfNeeded()
			XCTAssertEqual(clip.clipsToBounds, title == "一部", title)
			button.isHighlighted = false

			if title == "消す" {
				XCTAssertNotNil(button.configuration?.baseForegroundColor)
			}

			if title == "操作" {
				XCTAssertTrue(button.showsMenuAsPrimaryAction)
				let menu = try XCTUnwrap(button.menu)
				XCTAssertEqual(menu.title, "項目")
				XCTAssertEqual(menu.children.map(\.title), ["保存する", "選択中", "削除する"])
				XCTAssertEqual((menu.children[1] as? UIAction)?.state, .on)
				let last = try XCTUnwrap(menu.children[2] as? UIAction)
				XCTAssertTrue(last.attributes.contains([.destructive, .disabled]))
			} else {
				XCTAssertNil(button.menu)
			}
		}

		if #available(iOS 17.4, *) {
			let trigger = try XCTUnwrap(found.first { $0.configuration?.title == "操作" })
			let controller = try XCTUnwrap(root.window?.rootViewController)
			let receivingKeys = controller.isFirstResponder

			trigger.performPrimaryAction()
			_ = try await waitFor("標準を開いた")
			// 開き始めの通知だけでは UIKit がまだ中止を受け取れない。
			try await Task.sleep(nanoseconds: 1_000_000_000)
			trigger.contextMenuInteraction?.dismissMenu()
			_ = try await waitFor("標準を閉じた")
			XCTAssertEqual(controller.isFirstResponder, receivingKeys)
		}
	}
}
