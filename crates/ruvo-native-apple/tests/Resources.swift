// Swift の受け口だけを動かし、部品や写真に対応する実際の画面は作らない。
import Foundation

private var events: [String] = []
private var replies: [(Int32, [String])] = []

/// 手続きは呼ばず、受け口へ部品だけを登録する。
func ruvoModules() -> [NativeModule] {
	return []
}

/// 実際の部品に代えて、親からの取り外しと破棄の順番を記録する。
func ruvoViews() -> [String: () -> ViewBox] {
	return ["probe": { ProbeBox() }]
}

/// 親との接続を切った後で最後の参照を手放すことを確認する部品。
private final class ProbeBox: ViewBox {
	/// 表示するものはない。
	func update(_ data: Data) -> AnyObject? {
		return nil
	}

	/// 画面を外す時点を記録する。
	func dispose() {
		events.append("dispose")
	}

	/// 最後の参照を手放した時点を記録する。
	deinit {
		events.append("release")
	}
}

/// Rust が受け取るエラー番号と元の順序で返った写真の名前を記録する。
private func reply(_ id: UInt64) -> Reply {
	return Reply(id: id) { _, code, text in
		let photos: [[String: Any]]

		if let text = text {
			let data = Data(String(cString: text).utf8)

			photos = try! JSONSerialization.jsonObject(with: data) as! [[String: Any]]
		} else {
			photos = []
		}

		replies.append((code, photos.map { $0["name"] as! String }))
	}
}

/// 画像処理をせず、指定したバイト数のデータを返す。
private func photo(_ size: Int) -> SelectedPhoto {
	return SelectedPhoto(
		name: String(size), width: 1, height: 1, jpeg: Data(repeating: 0, count: size)
	)
}

@main
private enum ResourceTests {
	/// 部品の寿命を調べ、写真の変換中に上限や中止に達したときの処理回数を数える。
	@MainActor static func main() async {
		for _ in 0..<10 {
			let handle = ruvoViewCreate("probe")!

			ruvoViewRelease(handle)
		}

		precondition(events == Array(repeating: ["dispose", "release"], count: 10).flatMap { $0 })

		await sendPhotos([4, 1, 3], to: reply(1)) { photo($0) }
		precondition(replies.count == 1 && replies[0] == (0, ["4", "1", "3"]))

		// 2,799,996 バイトと残り 1 バイトの base64 で枠を使い切る。
		// 次の 1 バイトにも 4 文字が必要なので、その先の 10 枚は読まない。
		let sizes = [2_799_996, 1, 1] + Array(repeating: 50, count: 10)
		var read: [Int] = []

		await sendPhotos(sizes, to: reply(2)) { size in
			read.append(size)
			return photo(size)
		}
		precondition(read == [2_799_996, 1, 1])
		precondition(replies.count == 2 && replies[1] == (NativeError.tooLarge.rawValue, []))

		read.removeAll()
		await sendPhotos([10, 20, 30], to: reply(3)) { size in
			read.append(size)
			return size == 20 ? nil : photo(size)
		}
		precondition(read == [10, 20])
		precondition(replies.count == 3 && replies[2] == (NativeError.corrupt.rawValue, []))

		await cancelSelection()
	}

	/// 画面の代役で、取り消し時に始まった次の依頼が古い返答や二重の中止で消えないことを確かめる。
	private static func cancelSelection() async {
		let first = reply(4)
		let next = reply(5)
		let oldPicker = NSObject()
		let newPicker = NSObject()
		var selection = PhotoSelection()
		var read: [Int] = []
		var stops = 0

		selection.begin(oldPicker, (first, 100, 1))
		Bridge.remember(first)
		first.onCancel = {
			stops += 1
			precondition(selection.cancel(first))
			Bridge.remember(next)
			selection.begin(newPicker, (next, 200, 1))
			ruvoNativeCancel(first.id)
		}

		await sendPhotos([1, 2, 3], to: first) { size in
			read.append(size)
			ruvoNativeCancel(first.id)
			return photo(size)
		}
		ruvoNativeCancel(first.id)
		first.fail(.cancelled)
		precondition(read == [1] && stops == 1 && replies.count == 3)
		precondition(!selection.cancel(first) && selection.finish(oldPicker) == nil)
		precondition(selection.busy && next.isPending)
		precondition(selection.finish(newPicker)?.reply === next && !selection.busy)
		precondition(selection.finish(newPicker) == nil)
		await sendPhotos([6], to: next) { photo($0) }
		precondition(replies.count == 4 && replies[3] == (0, ["6"]))
	}
}
