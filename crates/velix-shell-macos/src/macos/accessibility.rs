//! 共通の読み上げ情報を AppKit の要素に変換する。
//!
//! ボタンと入力欄への操作を Engine に渡し、表示が変わっても同じ要素を再利用する。

use std::collections::HashMap;

use objc2::rc::{Retained, Weak};
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadOnly, Message, define_class, msg_send};
use objc2_app_kit::{
	NSAccessibility, NSAccessibilityButtonRole, NSAccessibilityCheckBoxRole,
	NSAccessibilityElement, NSAccessibilityFocusedUIElementChangedNotification,
	NSAccessibilityImageRole, NSAccessibilityLayoutChangedNotification, NSAccessibilityLinkRole,
	NSAccessibilityPostNotification, NSAccessibilityProgressIndicatorRole,
	NSAccessibilityRadioButtonRole, NSAccessibilitySliderRole, NSAccessibilityStaticTextRole,
	NSAccessibilityTextFieldRole, NSAccessibilityValueChangedNotification,
};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString};
use velix_platform::{NodeId, Role, SemanticsNode};
use velix_shell_macos::{focus, geometry};

use super::view::HostView;

/// ビューは OS への要素一覧を所有する。逆向きには弱参照だけを持つ。
struct Target {
	view: Weak<HostView>,
	id: NodeId,
}

define_class!(
	/// 支援技術の押下を受ける、ボタンと入力欄の代理。
	// SAFETY: NSAccessibilityElement の初期化と所有規則を守り、AppKit のメインスレッドだけで使う。
	#[unsafe(super(NSAccessibilityElement))]
	#[thread_kind = MainThreadOnly]
	#[ivars = Target]
	struct ActionElement;

	impl ActionElement {
		/// 現在も表示中で有効な要素だけが押下を受け取る。
		#[unsafe(method(accessibilityPerformPress))]
		fn press(&self) -> bool {
			let target = self.ivars();
			target.view.load().is_some_and(|view| {
				let handled = view.drive(|host| host.engine.accessibility_activate(target.id)).unwrap_or(false);
				if handled {
					view.draw();
				}
				handled
			})
		}
	}
);

/// 直前の情報と AppKit の代理。要素 ID が消えたときに参照も解放する。
#[derive(Default)]
pub struct Accessibility {
	nodes: Vec<SemanticsNode>,
	/// 枠を計算したときのビューの高さ。下端が基準なので、変わると全要素の枠も変わる。
	height: f64,
	items: HashMap<NodeId, Retained<NSAccessibilityElement>>,
}

/// 必要な要素だけに押下の機能を付ける。
fn create(view: &HostView, node: &SemanticsNode) -> Retained<NSAccessibilityElement> {
	let element = if node.pressable || node.role == Role::TextInput {
		let this = ActionElement::alloc(view.mtm()).set_ivars(Target {
			view: Weak::from_retained(&view.retain()),
			id: node.id,
		});
		// SAFETY: 親の init は追加引数がなく、初期化済みの同じ型を所有権付きで返す。
		let item: Retained<ActionElement> = unsafe { msg_send![super(this), init] };

		item.into_super()
	} else {
		NSAccessibilityElement::new()
	};

	// SAFETY: role は AppKit の不変定数。親は同じスレッド上で要素を所有する NSView。
	unsafe {
		element.setAccessibilityParent(Some(view));
		element.setAccessibilityRole(Some(match node.role {
			Role::Text => NSAccessibilityStaticTextRole,
			Role::Button => NSAccessibilityButtonRole,
			Role::TextInput => NSAccessibilityTextFieldRole,
			Role::Image => NSAccessibilityImageRole,
			Role::Link => NSAccessibilityLinkRole,
			// AppKit の見出しの役割は新しい OS だけにあるので、文字として公開する。
			Role::Heading => NSAccessibilityStaticTextRole,
			Role::Checkbox | Role::Switch => NSAccessibilityCheckBoxRole,
			Role::Radio | Role::Tab => NSAccessibilityRadioButtonRole,
			Role::Slider => NSAccessibilitySliderRole,
			Role::ProgressBar => NSAccessibilityProgressIndicatorRole,
		}));
	}
	element.setAccessibilityElement(true);
	element
}

/// 画面内の座標は親ビュー基準で渡す。ウィンドウの移動は AppKit が処理する。
///
/// `height` は親ビューの高さ。支援技術向けの枠だけは左下が原点なので、上下を直して渡す。
fn update(item: &NSAccessibilityElement, node: &SemanticsNode, height: f64) {
	let rect = node.bounds;
	let bottom = geometry::from_bottom(rect.y.into(), rect.height.into(), height);

	item.setAccessibilityFrameInParentSpace(NSRect::new(
		NSPoint::new(rect.x.into(), bottom),
		NSSize::new(rect.width.into(), rect.height.into()),
	));
	item.setAccessibilityEnabled(!node.disabled);
	item.setAccessibilityFocused(node.focused);
	let label = NSString::from_str(&node.label);

	if matches!(node.role, Role::Text | Role::Heading) {
		// SAFETY: 静的テキストの値は NSString であり、AppKit が必要な参照を保持する。
		unsafe { item.setAccessibilityValue(Some(&label)) };
	} else {
		item.setAccessibilityLabel(Some(&label));

		if node.role == Role::TextInput {
			let value = node.value.as_deref().map(NSString::from_str);

			// SAFETY: 値がある場合は NSString を渡す。パスワードの値は常に空にする。
			unsafe {
				item.setAccessibilityValue(value.as_deref().map(|text| &**text as &AnyObject))
			};
		}
	}
}

impl HostView {
	/// 描画後に読み上げ情報を反映する。値だけ変わるときは読み上げ位置を維持する。
	pub fn sync_accessibility(&self) {
		let nodes = {
			let host = self.ivars().host.borrow();
			let Some(host) = host.as_ref() else { return };

			host.engine.semantics()
		};
		let height = self.bounds().size.height;
		let mut state = self.ivars().accessibility.borrow_mut();
		let resized = state.height != height;

		if state.nodes == nodes && !resized {
			return;
		}

		state.height = height;
		let previous = std::mem::take(&mut state.nodes);
		let mut old = std::mem::take(&mut state.items);
		let by_id: HashMap<_, _> = previous.iter().map(|node| (node.id, node)).collect();
		let layout_changed = previous
			.iter()
			.map(|n| (n.id, n.role))
			.ne(nodes.iter().map(|n| (n.id, n.role)));
		let moved = focus::moved(&previous, &nodes);
		let mut changed = Vec::new();

		for node in &nodes {
			let before = by_id.get(&node.id).copied().filter(|n| n.role == node.role);
			let item = before
				.and_then(|_| old.remove(&node.id))
				.unwrap_or_else(|| create(self, node));

			if resized || before != Some(node) {
				update(&item, node, height);

				if before.is_some_and(|n| n.label != node.label || n.value != node.value) {
					changed.push(item.clone());
				}
			}

			state.items.insert(node.id, item);
		}

		state.nodes = nodes;
		drop(state);

		if layout_changed {
			self.refresh_accessibility_children();
		}

		for item in changed {
			// SAFETY: メインスレッドで、変更された生存中の要素と AppKit の定数を渡す。
			unsafe {
				NSAccessibilityPostNotification(&item, NSAccessibilityValueChangedNotification)
			};
		}

		if moved.is_some() {
			let target = self.focused_element();

			// SAFETY: メインスレッドで、生存中の要素かこのビューと、AppKit の定数を渡す。
			unsafe {
				NSAccessibilityPostNotification(
					&target,
					NSAccessibilityFocusedUIElementChangedNotification,
				);
			}
		}
	}

	/// キーボードの操作を受ける要素を返す。どの要素も受けていなければ、このビューを返す。
	pub fn focused_element(&self) -> Retained<AnyObject> {
		let state = self.ivars().accessibility.borrow();

		focus::focused(&state.nodes)
			.and_then(|id| state.items.get(&id).cloned())
			.map_or_else(|| self.retain().into(), Into::into)
	}

	/// ネイティブの診断ラベルがあれば、アプリの要素より前に読み上げる。
	pub fn refresh_accessibility_children(&self) {
		let children = {
			let state = self.ivars().accessibility.borrow();
			let status = self.ivars().status.borrow();
			let mut children: Vec<&AnyObject> = Vec::with_capacity(state.nodes.len() + 1);

			if let Some(label) = status.as_ref() {
				children.push(label);
			}

			for node in &state.nodes {
				children.push(&state.items[&node.id]);
			}

			NSArray::from_slice(&children)
		};

		// SAFETY: 子はメインスレッドで作成した NSAccessibility 対応オブジェクトで、配列が保持する。
		unsafe {
			self.setAccessibilityChildren(Some(&children));
			NSAccessibilityPostNotification(self, NSAccessibilityLayoutChangedNotification);
		}
	}
}
