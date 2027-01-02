// 日時選択とスクロールの回帰を、同梱版に重ねた実際の UIKit の部品で調べる。
//
// OS の部品は支援技術から隠しているため、テストホストの中でビューの階層を読む。
// 指の代わりに操作できる範囲は限られる。実際の指の操作は RuvoTests の testDateGestures で調べる。
import UIKit
import XCTest

/// 画面の更新ごとに、間隔の記録と状態の観察を行う。
@MainActor
private final class FrameRecorder: NSObject {
	private(set) var gaps: [CFTimeInterval] = []
	private var last: CFTimeInterval?
	private var link: CADisplayLink?
	private let sample: () -> Void

	init(_ sample: @escaping () -> Void = {}) {
		self.sample = sample
	}

	/// 主スレッドの止まりは、次の呼び出しの間隔として現れる。
	func start() {
		let link = CADisplayLink(target: self, selector: #selector(tick(_:)))

		link.add(to: .main, forMode: .common)
		self.link = link
	}

	func stop() {
		link?.invalidate()
		link = nil
	}

	@objc private func tick(_ link: CADisplayLink) {
		if let last {
			gaps.append(link.timestamp - last)
		}

		last = link.timestamp
		sample()
	}
}

@MainActor
final class DateTests: AppTestCase {
	/// すべての窓から、この型のビューを集める。シートやメニューの中も含む。
	private func views<T: UIView>(_ type: T.Type) -> [T] {
		func find(_ view: UIView) -> [T] {
			((view as? T).map { [$0] } ?? []) + view.subviews.flatMap(find)
		}

		return UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
			.flatMap(\.windows).flatMap(find)
	}

	/// 窓の中にあり、祖先を含めて隠れておらず、切り抜きの中に見えているか。
	private func isShown(_ view: UIView) -> Bool {
		guard let window = view.window else {
			return false
		}

		var visible = view.convert(view.bounds, to: window).intersection(window.bounds)
		var current: UIView? = view

		while let node = current {
			if node.isHidden || node.alpha < 0.01 {
				return false
			}

			if node.clipsToBounds {
				visible = visible.intersection(node.convert(node.bounds, to: window))
			}

			current = node.superview
		}

		return !visible.isNull && visible.width > 1 && visible.height > 1
	}

	private func pause(_ seconds: Double) async throws {
		try await Task.sleep(nanoseconds: UInt64(seconds * 1_000_000_000))
	}

	/// この型のビューが一つ見えるまで待つ。
	private func shown<T: UIView>(_ type: T.Type) async throws -> T {
		for _ in 0..<100 {
			let found = views(type).filter(isShown)

			if found.count == 1 {
				return found[0]
			}

			try await pause(0.05)
		}

		throw NSError(domain: "RuvoTests", code: 3, userInfo: [
			NSLocalizedDescriptionKey: "表示が一つになりません \(type) \(views(type).filter(isShown).count)",
		])
	}

	private func press(_ label: String) async throws {
		let item = try await waitFor(label)

		XCTAssertTrue(item.accessibilityActivate(), label)
	}

	/// 日付の欄は標準の UIDatePicker を使い、アプリが指定しない下限を付けない。
	///
	/// 下限が現在の 100 年前 (2027 年なら 1927 年) だと、年月の選択がそこから始まる長い一覧になる。
	private func checkDatePicker(_ scene: String) async throws {
		continueAfterFailure = false
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.ruvo.verify.dates")
		try await press(scene)
		try await pause(0.5)

		let isDate = { [self] (picker: UIDatePicker) in
			isShown(picker) && picker.datePickerMode != .time
		}

		// 欄に埋め込まれていなければ、日付の欄を押して開く画面を調べる。
		if !views(UIDatePicker.self).contains(where: isDate) {
			let labels = accessibilityLabels()

			XCTAssertFalse(labels.contains("YYYY"), "年月日を Ruvo の一覧で選ぶ欄になっています")
			try await press("YYYY-MM-DD")
			try await pause(1)
		}

		let pickers = views(UIDatePicker.self).filter(isDate)

		XCTAssertFalse(pickers.isEmpty, "日付の選択に UIDatePicker を使っていません")

		for picker in pickers {
			let year = picker.minimumDate.map { Calendar(identifier: .gregorian).component(.year, from: $0) }

			XCTAssertNil(year, "指定していない下限があります: \(year ?? 0) 年")
		}
	}

	/// 描画面が支援技術に公開している名前。
	private func accessibilityLabels() -> [String] {
		UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
			.compactMap { $0.keyWindow?.rootViewController?.view.accessibilityElements as? [NSObject] }
			.flatMap { $0.compactMap(\.accessibilityLabel) }
	}

	/// `display` も見た目も指定しない場合。
	func testDefaultDatePicker() async throws {
		try await checkDatePicker("既定の日時")
	}

	/// `display` を指定せず、`styles` で欄と帯の見た目だけを指定した場合。
	func testStyledDatePicker() async throws {
		try await checkDatePicker("装飾の日時")
	}

	/// OS のメニューを開いている間も、暦は同じ部品のまま同じ位置に見える。
	func testCalendarSurvivesMenu() async throws {
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.ruvo.verify.dates")
		try await press("暦とメニュー")
		let calendar = try await shown(UICalendarView.self)

		try await pause(0.5)
		let frame = calendar.convert(calendar.bounds, to: nil)

		for label in ["操作メニュー", "選択肢"] {
			try await press(label)
			var problems: Set<String> = []
			let recorder = FrameRecorder { [self] in
				let found = views(UICalendarView.self)

				if found.count != 1 || found.first !== calendar {
					problems.insert("暦が作り直されたか、外されました")
				} else if !isShown(calendar) {
					problems.insert("暦が隠れて、Ruvo の描画に切り替わりました")
				} else if calendar.convert(calendar.bounds, to: nil) != frame {
					problems.insert("暦の位置か大きさが変わりました")
				}
			}

			recorder.start()
			try await pause(1)
			recorder.stop()

			let menus = views(UIButton.self).filter { $0.menu != nil && $0.contextMenuInteraction != nil }

			// メニューが開かなければ、上の観察は意味がない。
			XCTAssertFalse(menus.isEmpty, "OS のメニューが開いていません \(label)")
			XCTAssertEqual(problems, [], label)

			for menu in menus {
				menu.contextMenuInteraction?.dismissMenu()
			}

			try await pause(1)
		}
	}

	/// 暦の月を続けて横へ送り、描画の間隔が長く空かないことを調べる。
	///
	/// しきい値はシミュレーターで校正していない仮の値。失敗したら出力の間隔を確かめる。
	func testMonthPaging() async throws {
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.ruvo.verify.dates")
		try await press("暦とメニュー")
		let calendar = try await shown(UICalendarView.self)

		func scrolls(_ view: UIView) -> [UIScrollView] {
			((view as? UIScrollView).map { [$0] } ?? []) + view.subviews.flatMap(scrolls)
		}

		try await pause(1)
		let pager = try XCTUnwrap(
			scrolls(calendar).first { $0.contentSize.width > $0.bounds.width * 1.5 },
			"月を横に送る UIScrollView が見つかりません")
		let recorder = FrameRecorder()
		var moved = 0

		recorder.start()
		defer { recorder.stop() }

		for direction in [1.0, 1.0, 1.0, -1.0, -1.0, -1.0] {
			let before = pager.contentOffset
			let target = CGPoint(x: before.x + pager.bounds.width * direction, y: before.y)

			pager.setContentOffset(target, animated: true)
			try await pause(0.15)

			// UIKit が位置を中央に戻すことがあるので、動き始めた直後の位置で調べる。
			if pager.contentOffset != before {
				moved += 1
			}

			try await pause(0.45)
		}

		recorder.stop()
		let worst = recorder.gaps.max() ?? 0
		let late = recorder.gaps.filter { $0 > 0.05 }.count

		print("暦の月送り: コマ \(recorder.gaps.count) 最大 \(Int(worst * 1000))ms 遅れ \(late)")
		XCTAssertEqual(moved, 6, "月が送られていません")
		XCTAssertLessThanOrEqual(late, 2, "50ms を超える間隔が多すぎます")
		XCTAssertLessThan(worst, 0.15, "描画が長く止まりました")
	}

	/// 外側の一覧が動く間、輪は作り直されず、行と大きさを保ち、一方向にだけ動く。
	func testWheelWhileOuterScrolls() async throws {
		XCTAssertEqual(Bundle.main.bundleIdentifier, "dev.ruvo.verify.dates")
		try await press("輪と外側")
		let wheel = try await shown(UIPickerView.self)

		try await pause(1)
		let size = wheel.bounds.size
		let row = wheel.selectedRow(inComponent: 0)

		XCTAssertEqual(row, 9)

		// 送りは内容が上へ動くので y が減る。戻しはその逆。
		for (label, direction) in [("外側を送る", -1.0), ("外側を戻す", 1.0)] {
			var positions = [Double(wheel.convert(wheel.bounds, to: nil).minY)]
			var problems: Set<String> = []
			let recorder = FrameRecorder { [self] in
				let found = views(UIPickerView.self)

				if found.count != 1 || found.first !== wheel {
					problems.insert("輪が作り直されたか、外されました")
					return
				}

				if !isShown(wheel) {
					problems.insert("輪が隠れました")
				}

				if wheel.bounds.size != size {
					problems.insert("輪の大きさが変わりました")
				}

				if wheel.selectedRow(inComponent: 0) != row {
					problems.insert("選んだ行が変わりました")
				}

				positions.append(Double(wheel.convert(wheel.bounds, to: nil).minY))
			}

			recorder.start()
			try await press(label)
			try await pause(1.5)
			recorder.stop()

			let steps = zip(positions.dropFirst(), positions).map { ($0 - $1) * direction }
			let back = steps.filter { $0 < -0.5 }

			XCTAssertEqual(problems, [], label)
			XCTAssertTrue(back.isEmpty, "\(label): 逆向きに動きました \(back)")
			XCTAssertEqual((positions.last! - positions.first!) * direction, 160, accuracy: 2, label)
		}
	}
}
