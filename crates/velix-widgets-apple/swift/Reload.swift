// アプリの本体から呼ぶ、描き直しの依頼。WidgetCenter は Swift からしか使えない。
import WidgetKit

/// 指定した名前のウィジェットに、保存し直した表示データを読ませる。
@_cdecl("velix_widgets_reload")
public func reload(_ name: UnsafePointer<CChar>) {
	WidgetCenter.shared.reloadTimelines(ofKind: String(cString: name))
}
