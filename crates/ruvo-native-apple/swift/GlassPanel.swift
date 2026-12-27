// 見出しと説明を持つ Liquid Glass の板を、画面に重ねる部品にする。ruvo の GlassPanel が使う。
// iOS 26 より前は、通常のぼかしになる。
import UIKit

/// TS から届く部品の値。
private struct PanelProps: Decodable {
	let title: String?
	let subtitle: String?
	let clear: Bool?
	let tint: String?
	let radius: Double?
	let interactive: Bool?
}

private struct PanelMessage: Decodable {
	let instance: Int
	let props: PanelProps
}

/// `#rrggbb` を色にする。ほかの形は nil。
private func panelColor(_ text: String?) -> UIColor? {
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

private final class RuvoPanelView: UIVisualEffectView {
	let title = UILabel()
	let subtitle = UILabel()
	var send: (() -> Void)?
	/// 最後に設定したガラスの種類、色、反応の有無。同じなら効果を作り直さない。
	var look: (Bool, String?, Bool)?

	@objc func tapped() {
		send?()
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

		let view = panel ?? make()
		let props = message.props
		let instance = message.instance
		let clear = props.clear == true

		panel = view
		view.send = { Bridge.emit("glassPanel", "v\(instance)_tap", true) }
		view.title.text = props.title
		view.subtitle.text = props.subtitle
		view.layer.cornerRadius = CGFloat(props.radius ?? 24)

		let interactive = props.interactive == true
		let look = view.look

		if look?.0 != clear || look?.1 != props.tint || look?.2 != interactive {
			view.look = (clear, props.tint, interactive)
			apply(view, clear: clear, tint: panelColor(props.tint), interactive: interactive)
		}

		return view
	}

	/// 文字を縦に並べた板を作る。
	private func make() -> RuvoPanelView {
		let view = RuvoPanelView(effect: nil)

		view.clipsToBounds = true
		view.layer.cornerCurve = .continuous
		view.title.font = .preferredFont(forTextStyle: .headline)
		view.subtitle.font = .preferredFont(forTextStyle: .subheadline)
		view.subtitle.textColor = .secondaryLabel
		view.subtitle.numberOfLines = 0

		let stack = UIStackView(arrangedSubviews: [view.title, view.subtitle])

		stack.axis = .vertical
		stack.spacing = 4
		stack.translatesAutoresizingMaskIntoConstraints = false
		view.contentView.addSubview(stack)
		NSLayoutConstraint.activate([
			stack.leadingAnchor.constraint(equalTo: view.contentView.leadingAnchor, constant: 16),
			stack.trailingAnchor.constraint(equalTo: view.contentView.trailingAnchor, constant: -16),
			stack.centerYAnchor.constraint(equalTo: view.contentView.centerYAnchor),
		])
		view.addGestureRecognizer(
			UITapGestureRecognizer(target: view, action: #selector(RuvoPanelView.tapped))
		)
		return view
	}

	private func apply(_ view: RuvoPanelView, clear: Bool, tint: UIColor?, interactive: Bool) {
		if #available(iOS 26.0, *) {
			let glass = UIGlassEffect(style: clear ? .clear : .regular)

			glass.isInteractive = interactive
			glass.tintColor = tint?.withAlphaComponent(0.35)
			view.effect = glass
		} else {
			view.effect = UIBlurEffect(style: clear ? .systemUltraThinMaterial : .systemMaterial)
			view.contentView.backgroundColor = tint?.withAlphaComponent(0.2)
		}
	}
}
