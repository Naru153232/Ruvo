// 見出しと説明を持つ Liquid Glass の板を、macOS の画面に重ねる部品にする。ruvo の GlassPanel が使う。
// macOS 26 より前は、通常のぼかしになる。
import AppKit

/// TS から届く部品の値。
private struct PanelProps: Decodable {
	let title: String?
	let subtitle: String?
	let clear: Bool?
	let tint: String?
	let radius: Double?
}

private struct PanelMessage: Decodable {
	let instance: Int
	let props: PanelProps
}

/// `#rrggbb` を色にする。ほかの形は nil。
private func panelColor(_ text: String?) -> NSColor? {
	guard let text = text, text.count == 7, text.hasPrefix("#"),
		let value = UInt32(text.dropFirst(), radix: 16)
	else {
		return nil
	}

	return NSColor(
		srgbRed: CGFloat((value >> 16) & 0xff) / 255,
		green: CGFloat((value >> 8) & 0xff) / 255,
		blue: CGFloat(value & 0xff) / 255,
		alpha: 1
	)
}

/// 背景と文字を重ねた板。
private final class RuvoPanelView: NSView {
	let title = NSTextField(labelWithString: "")
	let subtitle = NSTextField(wrappingLabelWithString: "")
	/// 文字を縦に並べた中身。
	let content = NSView()
	let background: NSView
	var send: (() -> Void)?

	init() {
		if #available(macOS 26.0, *) {
			let glass = NSGlassEffectView()

			glass.contentView = content
			background = glass
		} else {
			let blur = NSVisualEffectView()

			blur.blendingMode = .withinWindow
			blur.state = .active
			blur.wantsLayer = true
			blur.layer?.masksToBounds = true
			blur.addSubview(content)
			content.autoresizingMask = [.width, .height]
			background = blur
		}

		super.init(frame: .zero)
		background.autoresizingMask = [.width, .height]
		addSubview(background)

		title.font = .preferredFont(forTextStyle: .headline)
		subtitle.font = .preferredFont(forTextStyle: .subheadline)
		subtitle.textColor = .secondaryLabelColor
		// 文字の選択より、板を押す操作を優先する。
		subtitle.isSelectable = false

		let stack = NSStackView(views: [title, subtitle])

		stack.orientation = .vertical
		stack.alignment = .leading
		stack.spacing = 4
		stack.translatesAutoresizingMaskIntoConstraints = false
		content.addSubview(stack)
		NSLayoutConstraint.activate([
			stack.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 16),
			stack.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -16),
			stack.centerYAnchor.constraint(equalTo: content.centerYAnchor),
		])
		addGestureRecognizer(NSClickGestureRecognizer(target: self, action: #selector(clicked)))
	}

	required init?(coder: NSCoder) {
		return nil
	}

	@objc func clicked() {
		send?()
	}

	/// 種類、色、角の丸みを反映する。
	func style(clear: Bool, tint: NSColor?, radius: CGFloat) {
		if #available(macOS 26.0, *), let glass = background as? NSGlassEffectView {
			glass.style = clear ? .clear : .regular
			glass.tintColor = tint?.withAlphaComponent(0.35)
			glass.cornerRadius = radius
		} else if let blur = background as? NSVisualEffectView {
			blur.material = clear ? .hudWindow : .popover
			blur.layer?.cornerRadius = radius
			content.wantsLayer = true
			content.layer?.backgroundColor = tint?.withAlphaComponent(0.2).cgColor
		}
	}
}

/// 板一つと、押下を TS に知らせる受け口。
@MainActor final class RuvoGlassPanelBox: ViewBox {
	private var panel: RuvoPanelView?

	nonisolated init() {}

	func update(_ data: Data) -> AnyObject? {
		guard let message = try? JSONDecoder().decode(PanelMessage.self, from: data) else {
			return panel
		}

		let view = panel ?? RuvoPanelView()
		let props = message.props
		let instance = message.instance

		panel = view
		view.send = { Bridge.emit("glassPanel", "v\(instance)_tap", true) }
		view.title.stringValue = props.title ?? ""
		view.title.isHidden = props.title == nil
		view.subtitle.stringValue = props.subtitle ?? ""
		view.subtitle.isHidden = props.subtitle == nil
		view.style(
			clear: props.clear == true, tint: panelColor(props.tint),
			radius: CGFloat(props.radius ?? 24)
		)
		return view
	}
}
