// アプリの Swift のコードと TS の間で、引数、戻り値、続けて届く値を受け渡す。
//
// アプリのソースに Swift のファイルがあるときだけ、CLI がライブラリに入れる。受け口のクラスは
// CLI が作り (crates/velix-cli/src/native/swift.rs)、ここにある変換を使う。
import Foundation

#if canImport(UIKit)
import UIKit
#else
import AppKit
#endif

#if canImport(UIKit)
/// この OS の表示の型。
public typealias VelixPlatformView = UIView
#else
public typealias VelixPlatformView = NSView
#endif

/// TS の TSX から使える UI 部品。ファイル名と同じ名前のクラスを、これに合わせて書く。
///
/// SwiftUI の表示は、UIHostingController か NSHostingView に入れて返す。
public protocol VelixComponent: AnyObject {
	/// TSX の属性。
	associatedtype Props: Decodable
	init()
	/// 表示を一度だけ作る。
	@MainActor func makeView(_ events: VelixEvents) -> VelixPlatformView
	/// 属性が届くたびに呼ぶ。最初の表示の直後にも呼ぶ。
	@MainActor func updateView(_ view: VelixPlatformView, _ props: Props)
}

/// 部品から TS の `on...` に値を送る窓口。
public struct VelixEvents {
	let unit: String
	let instance: Int

	/// `send("change", value)` は、TS の `onChange` に届く。どのスレッドから呼んでもよい。
	public func send<T: Encodable>(_ name: String, _ value: T) {
		Velix.emit("v\(instance)_\(name)", value, from: unit)
	}

	/// 値を付けずに送る。
	public func send(_ name: String) {
		Velix.emit("v\(instance)_\(name)", from: unit)
	}
}

/// TS から届く一件。
private struct ViewMessage<Props: Decodable>: Decodable {
	let instance: Int
	let props: Props
}

/// 部品と、その表示を一組にする。
@MainActor final class ComponentBox<Component: VelixComponent>: ViewBox {
	private lazy var component = Component()
	private let unit: String
	private var view: VelixPlatformView?

	nonisolated init(unit: String) {
		self.unit = unit
	}

	func update(_ data: Data) -> AnyObject? {
		guard let message = try? decoder.decode(ViewMessage<Component.Props>.self, from: data) else {
			return view
		}

		let shown = view
			?? component.makeView(VelixEvents(unit: unit, instance: message.instance))

		view = shown
		component.updateView(shown, message.props)
		return shown
	}
}

/// アプリの Swift のコードから使う窓口。
public enum Velix {
	/// TS の `onEvent(名前, ...)` に値を送る。どのスレッドから呼んでもよい。
	///
	/// 送り元は、書いたファイルの名前で決まる。別のファイルから送るときは from で名前を渡す。
	public static func emit<T: Encodable>(
		_ name: String, _ value: T, from unit: String? = nil, file: String = #fileID
	) {
		guard let data = try? encoder.encode(Envelope(value: value)),
			let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
		else {
			return
		}

		Bridge.emit(module(unit, file), name, object["value"])
	}

	/// 辞書をそのまま送る。値は数、文字列、真偽値、配列、辞書に限る。
	public static func emit(
		_ name: String, _ value: [String: Any], from unit: String? = nil, file: String = #fileID
	) {
		Bridge.emit(module(unit, file), name, value)
	}

	/// 値を付けずに送る。
	public static func emit(_ name: String, from unit: String? = nil, file: String = #fileID) {
		Bridge.emit(module(unit, file), name, nil)
	}

	#if canImport(UIKit)
	/// 画面を重ねて出せる、一番上の表示。
	@MainActor public static var viewController: UIViewController? {
		return Bridge.presenter()
	}
	#else
	/// アプリのウィンドウ。
	@MainActor public static var window: NSWindow? {
		return NSApplication.shared.keyWindow ?? NSApplication.shared.windows.first
	}
	#endif

	/// ファイル名から、ホストが使う機能の名前を作る。
	private static func module(_ unit: String?, _ file: String) -> String {
		let last = file.split(separator: "/").last.map(String.init) ?? file

		return "app_" + (unit ?? (last.hasSuffix(".swift") ? String(last.dropLast(6)) : last))
	}
}

/// 値がないときも `{"value": null}` にする入れ物。
private struct Envelope<T: Encodable>: Encodable {
	let value: T
}

/// JS の Date.getTime() と同じミリ秒にそろえる。
private let encoder: JSONEncoder = {
	let encoder = JSONEncoder()

	encoder.dateEncodingStrategy = .millisecondsSince1970
	return encoder
}()

private let decoder: JSONDecoder = {
	let decoder = JSONDecoder()

	decoder.dateDecodingStrategy = .millisecondsSince1970
	return decoder
}()

/// 引数を読めなかったときの説明。
private struct ArgumentError: LocalizedError {
	let index: Int
	let kind: String

	var errorDescription: String? {
		return "\(index + 1) 番目の引数を \(kind) として読めません"
	}
}

/// 並びで届いた引数。
struct Arguments {
	private let items: [Any]

	init(_ args: Args) {
		items = args.value as? [Any] ?? []
	}

	/// 省かれた引数は null として読む。
	private func item(_ index: Int) -> Any {
		return index < items.count ? items[index] : NSNull()
	}

	/// TS のコールバックの番号を読む。
	func callback(_ index: Int) throws -> Int {
		guard let id = (item(index) as? [String: Any])?["velixCallback"] as? Int else {
			throw ArgumentError(index: index, kind: "関数")
		}

		return id
	}

	/// Codable の値として読む。
	func decode<T: Decodable>(_ index: Int) throws -> T {
		do {
			let data = try JSONSerialization.data(withJSONObject: item(index), options: [.fragmentsAllowed])

			return try decoder.decode(T.self, from: data)
		} catch {
			throw ArgumentError(index: index, kind: "\(T.self)")
		}
	}

	/// Any を含む型は、JSON の値のまま渡す。
	func cast<T>(_ index: Int) throws -> T {
		let found = item(index)
		let value: Any? = found is NSNull ? nil : found

		guard let result = value as? T else {
			throw ArgumentError(index: index, kind: "\(T.self)")
		}

		return result
	}
}

extension Reply {
	/// 値を返さない関数が終わった。
	func answer() {
		ok([String: Any]())
	}

	/// 関数の戻り値を返す。
	func answer<T: Encodable>(_ value: T) {
		guard let data = try? encoder.encode(Envelope(value: value)),
			let text = String(data: data, encoding: .utf8)
		else {
			return fail(.corrupt)
		}

		ok(text: text)
	}

	/// Any を含む戻り値を返す。
	func answer(any value: Any?) {
		ok(["value": value ?? NSNull()])
	}

	/// 関数が投げたエラーの説明を返す。TS では NativeCodeError になる。
	func answer(_ error: Error) {
		let text: String

		if let known = (error as? LocalizedError)?.errorDescription {
			text = known
		} else if type(of: error) is NSError.Type {
			text = error.localizedDescription
		} else {
			text = "\(error)"
		}

		ok(["error": text])
	}
}
