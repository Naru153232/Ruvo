// OS 標準のタブバー (UITabBar) を、画面に重ねる部品にする。ruvo/native-tabs が使う。
// iOS 26 以降の SDK で作ると、OS が Liquid Glass の見た目にする。
import UIKit

/// TS から届くタブ一つ。
private struct TabItem: Decodable, Equatable {
	let value: String
	let label: String
	let icon: String?
	let selectedIcon: String?
	let badge: String?
	let disabled: Bool?
}

/// TS から届く部品の値。
private struct TabProps: Decodable {
	let items: [TabItem]
	let selected: String?
	let tint: String?
}

private struct TabMessage: Decodable {
	let instance: Int
	let props: TabProps
}

/// `#rrggbb` を色にする。ほかの形は nil。
private func tabColor(_ text: String?) -> UIColor? {
	guard let text = text, text.count == 7, text.hasPrefix("#"),
		let value = UInt32(text.dropFirst(), radix: 16)
	else {
		return nil
	}

	return UIColor(
		red: CGFloat((value >> 16) & 0xff) / 255,
		green: CGFloat((value >> 8) & 0xff) / 255,
		blue: CGFloat(value & 0xff) / 255,
		alpha: 1
	)
}

/// タブバー一つと、選択を TS に知らせる受け口。
@MainActor final class RuvoTabBarBox: NSObject, ViewBox, UITabBarDelegate {
	private var bar: UITabBar?
	private var shown: [TabItem] = []
	private var instance = 0

	nonisolated override init() {
		super.init()
	}

	func update(_ data: Data) -> AnyObject? {
		guard let message = try? JSONDecoder().decode(TabMessage.self, from: data) else {
			return bar
		}

		let view = bar ?? UITabBar()
		let props = message.props

		bar = view
		instance = message.instance
		view.delegate = self

		if shown != props.items {
			shown = props.items
			view.items = shown.enumerated().map { index, item in
				let image = item.icon.flatMap { UIImage(systemName: $0) }
				let made = UITabBarItem(title: item.label, image: image, tag: index)

				made.selectedImage = item.selectedIcon.flatMap { UIImage(systemName: $0) } ?? image
				made.badgeValue = item.badge
				made.isEnabled = item.disabled != true
				return made
			}
		}

		if let index = shown.firstIndex(where: { $0.value == props.selected }) {
			view.selectedItem = view.items?[index]
		} else {
			view.selectedItem = nil
		}

		view.tintColor = tabColor(props.tint)
		return view
	}

	/// 押されたタブの値を送る。選び直しも送る。
	func tabBar(_ tabBar: UITabBar, didSelect item: UITabBarItem) {
		if shown.indices.contains(item.tag) {
			Bridge.emit("tabBar", "v\(instance)_select", shown[item.tag].value)
		}
	}
}
