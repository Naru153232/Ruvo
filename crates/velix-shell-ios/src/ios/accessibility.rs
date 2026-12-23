//! Canvas 上の要素を UIKit の支援技術に公開し、VoiceOver の操作を Engine に渡す。
//! 表示の更新では識別子と役割が同じ要素を再利用して、読み上げの位置を保つ。

use std::collections::HashMap;

use objc2::rc::{Retained, Weak};
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadOnly, Message, define_class, msg_send};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSString};
use objc2_ui_kit::{
	NSObjectUIAccessibilityContainer, UIAccessibilityElement,
	UIAccessibilityLayoutChangedNotification, UIAccessibilityPostNotification,
	UIAccessibilityTraitButton, UIAccessibilityTraitImage, UIAccessibilityTraitNotEnabled,
	UIAccessibilityTraitStaticText,
};
use velix_platform::{NodeId, Role, SemanticsNode};

use super::text_view::TextView;

/// コンテナーが要素を所有するため、逆向きには弱参照だけを置く。
struct Target {
	view: Weak<TextView>,
	id: NodeId,
}

define_class!(
	/// 読み上げ中のダブルタップを受ける、ボタンと入力欄の代理。
	// SAFETY: UIKit のメインスレッド上で作成、操作、解放し、親の初期化規則を守る。
	#[unsafe(super(UIAccessibilityElement))]
	#[thread_kind = MainThreadOnly]
	#[ivars = Target]
	struct ActionElement;

	impl ActionElement {
		/// 画面の変更や終了の後に届いた操作は、要素が有効な間だけ受け入れる。
		#[unsafe(method(accessibilityActivate))]
		fn activate(&self) -> bool {
			let target = self.ivars();
			target.view.load().and_then(|view| view.ivars().controller.load()).is_some_and(|controller| {
				let mut handled = false;
				controller.drive(|host| handled = host.engine.accessibility_activate(target.id));
				handled
			})
		}
	}
);

/// Engine から前回届いた表示と、それに対応する UIKit の要素。
#[derive(Default)]
pub struct Accessibility {
	last: Vec<SemanticsNode>,
	items: HashMap<NodeId, Retained<UIAccessibilityElement>>,
}

/// 親のビューを含むビュー階層を作らず、読み上げ専用の要素だけを作成する。
fn create(view: &TextView, node: &SemanticsNode) -> Retained<UIAccessibilityElement> {
	if matches!(node.role, Role::Button | Role::TextInput) {
		let this = ActionElement::alloc(view.mtm()).set_ivars(Target {
			view: Weak::from_retained(&view.retain()),
			id: node.id,
		});
		// SAFETY: UIView は有効な UIAccessibilityContainer。親の指定初期化子で同じ型を得る。
		let item: Retained<ActionElement> =
			unsafe { msg_send![super(this), initWithAccessibilityContainer: view] };
		item.into_super()
	} else {
		// SAFETY: メインスレッドの生存中の UIView をコンテナーとして渡す。
		unsafe {
			UIAccessibilityElement::initWithAccessibilityContainer(
				UIAccessibilityElement::alloc(view.mtm()),
				view,
			)
		}
	}
}

/// 座標はコンテナー基準のポイント。UIKit がスクリーンの向きと拡大率を適用する。
fn update(item: &UIAccessibilityElement, node: &SemanticsNode) {
	item.setIsAccessibilityElement(true);
	item.setAccessibilityLabel(Some(&NSString::from_str(&node.label)));
	let value = node.value.as_deref().map(NSString::from_str);
	item.setAccessibilityValue(value.as_deref());
	let rect = node.bounds;
	item.setAccessibilityFrameInContainerSpace(CGRect::new(
		CGPoint::new(rect.x.into(), rect.y.into()),
		CGSize::new(rect.width.into(), rect.height.into()),
	));
	// SAFETY: すべて UIKit が定義する不変の定数で、メインスレッドから読み込む。
	let traits = unsafe {
		let role = match node.role {
			Role::Button | Role::TextInput => UIAccessibilityTraitButton,
			Role::Text => UIAccessibilityTraitStaticText,
			Role::Image => UIAccessibilityTraitImage,
		};
		if node.disabled {
			role | UIAccessibilityTraitNotEnabled
		} else {
			role
		}
	};
	item.setAccessibilityTraits(traits);
	if node.role == Role::TextInput {
		item.setAccessibilityHint(Some(&NSString::from_str("ダブルタップで編集")));
	}
}

impl TextView {
	/// 描画が完了した要素を表示順に並べる。表示外になったものはこの更新で解放する。
	pub fn sync_accessibility(&self, mut nodes: Vec<SemanticsNode>) {
		nodes.retain(|n| n.role != Role::Image || !n.label.is_empty());
		let mut state = self.ivars().accessibility.borrow_mut();
		if nodes == state.last {
			return;
		}
		let last = std::mem::take(&mut state.last);
		let mut items = std::mem::take(&mut state.items);
		let changed = nodes
			.iter()
			.map(|n| (n.id, n.role))
			.ne(last.iter().map(|n| (n.id, n.role)));
		let previous: HashMap<_, _> = last.iter().map(|n| (n.id, n)).collect();
		for node in &nodes {
			let before = previous
				.get(&node.id)
				.copied()
				.filter(|n| n.role == node.role);
			let item = before
				.and_then(|_| items.remove(&node.id))
				.unwrap_or_else(|| create(self, node));
			if before != Some(node) {
				update(&item, node);
			}
			state.items.insert(node.id, item);
		}
		state.last = nodes;
		drop(state);
		if changed {
			self.refresh_accessibility();
		}
	}

	/// 画面構成が変わったとき、診断用の UILabel も一緒に読み上げ対象にする。
	pub fn refresh_accessibility(&self) {
		let elements = {
			let state = self.ivars().accessibility.borrow();
			let status = self.ivars().status.borrow();
			let mut items: Vec<&AnyObject> = Vec::with_capacity(state.last.len() + 1);
			if let Some(label) = status.as_ref() {
				items.push(label);
			}
			for node in &state.last {
				items.push(&state.items[&node.id]);
			}
			NSArray::from_slice(&items)
		};
		// SAFETY: メインスレッドで配列が保持する UIKit 要素だけを渡す。通知は引数なしでよい。
		unsafe {
			self.setAccessibilityElements(Some(&elements), self.mtm());
			UIAccessibilityPostNotification(UIAccessibilityLayoutChangedNotification, None);
		}
	}
}
