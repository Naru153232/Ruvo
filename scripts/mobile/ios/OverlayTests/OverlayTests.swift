// 任意の TSX を載せた UIKit の画面、退場と再表示、手動表示の切り替えを調べる。
import UIKit
import XCTest

@MainActor
final class OverlayTests: AppTestCase {
	/// 実行中のアプリの画面の管理を返す。
	private func root() throws -> UIViewController {
		let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }

		return try XCTUnwrap(scenes.compactMap { $0.keyWindow?.rootViewController }.first)
	}

	/// 描画面を移した先から、ラベルとそれを持つビューを探す。
	private func item(_ label: String, in view: UIView) -> (NSObject, UIView)? {
		if let items = view.accessibilityElements as? [NSObject],
			let found = items.first(where: { $0.accessibilityLabel == label }) {
			return (found, view)
		}

		for child in view.subviews {
			if let result = item(label, in: child) {
				return result
			}
		}

		return nil
	}

	/// 画面の開閉と同じ位置で読み上げ要素も使えるまで待つ。
	private func shown(_ label: String, on root: UIViewController) async throws -> UIViewController {
		for _ in 0..<120 {
			if let screen = root.presentedViewController, !screen.isBeingDismissed,
				!screen.isBeingPresented, screen.view.window != nil,
				let (_, holder) = item(label, in: screen.view), holder.window != nil {
				return screen
			}

			try await Task.sleep(nanoseconds: 50_000_000)
		}

		throw NSError(domain: "RuvoTests", code: 4, userInfo: [
			NSLocalizedDescriptionKey: "UIKit の画面の中に要素がありません " + label,
		])
	}

	/// アプリが閉じて描画面が元の画面に戻るまで待つ。
	private func close(_ screen: UIViewController, on root: UIViewController) async throws {
		let (button, _) = try XCTUnwrap(item("中から閉じる", in: screen.view))

		XCTAssertTrue(button.accessibilityActivate())
		for _ in 0..<100 {
			if root.presentedViewController == nil, item("確認を開く", in: root.view) != nil,
				item("中から閉じる", in: root.view) == nil {
				XCTAssertNil(screen.view.window)
				return
			}

			try await Task.sleep(nanoseconds: 50_000_000)
		}

		XCTFail("閉じた後も画面が残っています")
	}

	/// 中央と左右では切り抜きが TSX の面に合う。下から出す従来のシートは高さも調べる。
	private func check(_ name: String, screen: UIViewController) throws {
		let (_, panel) = try XCTUnwrap(item(name + "の中身", in: screen.view))
		let frame = panel.convert(panel.bounds, to: screen.view)
		let bounds = screen.view.bounds

		switch name {
		case "全画面":
			XCTAssertEqual(screen.modalPresentationStyle, .fullScreen)
			XCTAssertEqual(frame, bounds)
		case "確認", "左", "右":
			XCTAssertEqual(screen.modalPresentationStyle, .overFullScreen)
			XCTAssertTrue(panel.clipsToBounds)
			XCTAssertGreaterThan(frame.width, 1)
			XCTAssertLessThan(frame.width, bounds.width)
			if name == "確認" {
				XCTAssertEqual(frame.midX, bounds.midX, accuracy: 1)
				XCTAssertEqual(frame.midY, bounds.midY, accuracy: 1)
			} else if name == "左" {
				XCTAssertEqual(frame.minX, bounds.minX, accuracy: 1)
			} else {
				XCTAssertEqual(frame.maxX, bounds.maxX, accuracy: 1)
			}
		default:
			let sheet = try XCTUnwrap(screen.sheetPresentationController)

			XCTAssertEqual(sheet.detents.count, name == "高さ" ? 2 : 1)
			if name == "高さ" {
				XCTAssertTrue(sheet.prefersGrabberVisible)
			}
		}
	}

	/// 既定の各表示は UIKit を使い、退場中の再表示と native=false も正しく切り替える。
	func testOverlays() async throws {
		continueAfterFailure = false
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.ruvo.verify.overlays")
		let root = try root()

		for name in ["全画面", "確認", "左", "右", "下", "高さ"] {
			let open = try await waitFor(name + "を開く")
			XCTAssertTrue(open.accessibilityActivate())
			var screen = try await shown(name + "の中身", on: root)

			try check(name, screen: screen)

			if name == "確認" {
				let (again, _) = try XCTUnwrap(item("もう一度表示", in: screen.view))

				XCTAssertTrue(again.accessibilityActivate())
				screen = try await shown("再表示済み", on: root)
				try check(name, screen: screen)

				// 前の面の退場を待たずに、別の種類の面を開く。
				let (change, _) = try XCTUnwrap(item("右へ切替", in: screen.view))

				XCTAssertTrue(change.accessibilityActivate())
				screen = try await shown("右の中身", on: root)
				try check("右", screen: screen)
			}

			try await close(screen, on: root)
		}

		let manual = try await waitFor("手動を開く")
		XCTAssertTrue(manual.accessibilityActivate())
		_ = try await waitFor("手動の中身")
		XCTAssertNil(root.presentedViewController)
	}
}
