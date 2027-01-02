// 実際の同梱版で、吹き出しと通知に重なる UIKit のガラスと閉じた後の除去を調べる。
import UIKit
import XCTest

@MainActor
final class GlassTests: AppTestCase {
	/// 古い SDK でもコンパイルできるように、OS のガラスを実行時に判別する。
	private func glasses(in view: UIView) -> [UIVisualEffectView] {
		if let effect = view as? UIVisualEffectView,
			let type = NSClassFromString("UIGlassEffect"), effect.effect?.isKind(of: type) == true {
			return [effect]
		}

		return view.subviews.flatMap { glasses(in: $0) }
	}

	/// ガラスと祖先が表示中で、文字やボタンの中心がガラスの中にあることを確かめる。
	private func checkGlass(_ glass: UIView, at point: CGPoint, in root: UIView) {
		XCTAssertNotNil(glass.window)
		XCTAssertFalse(glass.isUserInteractionEnabled)
		var current: UIView? = glass

		while let view = current {
			XCTAssertFalse(view.isHidden)
			XCTAssertGreaterThan(view.alpha, 0.01)

			if view === glass || view.clipsToBounds {
				XCTAssertTrue(view.convert(view.bounds, to: root).contains(point))
			}

			current = view.superview
		}
	}

	/// 閉じる動きの後、隠しただけのガラスも含めて残っていないことを確かめる。
	private func waitForRemoval(_ label: String, in root: UIView) async throws {
		for _ in 0..<100 {
			let items = try XCTUnwrap(root.accessibilityElements as? [NSObject])

			if !items.contains(where: { $0.accessibilityLabel == label }) && glasses(in: root).isEmpty {
				return
			}

			try await Task.sleep(nanoseconds: 50_000_000)
		}

		XCTFail("閉じた後も表示が残っています " + label)
	}

	/// 表示の開始直後は透明なので、文字が現れてから開く動きの分だけ待つ。
	private func check(_ open: String, _ label: String, close: String, enabled: Bool) async throws {
		let button = try await waitFor(open)
		XCTAssertTrue(button.accessibilityActivate())
		let item = try await waitFor(label)
		let target = try XCTUnwrap(item as? UIAccessibilityElement)
		let root = try XCTUnwrap(target.accessibilityContainer as? UIView)
		try await Task.sleep(nanoseconds: 300_000_000)

		let views = glasses(in: root)

		if #available(iOS 26, *), enabled {
			XCTAssertEqual(views.count, 1, open)
			let frame = target.accessibilityFrameInContainerSpace
			let center = CGPoint(x: frame.midX, y: frame.midY)
			checkGlass(try XCTUnwrap(views.first), at: center, in: root)
		} else {
			XCTAssertTrue(views.isEmpty, open)
		}

		let dismiss = try await waitFor(close)
		XCTAssertTrue(dismiss.accessibilityActivate())
		try await waitForRemoval(label, in: root)

		for view in views {
			XCTAssertNil(view.window, open)
		}
	}

	/// iOS 26 以降は既定の面だけに OS のガラスを使い、それ以前は Ruvo が描く。
	func testGlass() async throws {
		continueAfterFailure = false
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.ruvo.verify.glass")
		try await check("面を開く", "面を閉じる", close: "面を閉じる", enabled: true)
		try await check("通常の面を開く", "面を閉じる", close: "面を閉じる", enabled: false)
		try await check("通知する", "保存しました", close: "通知を消す", enabled: true)
		try await check("通常の通知を出す", "保存しました", close: "通知を消す", enabled: false)
	}
}
