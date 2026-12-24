//! 共通の読み上げ情報を、AT-SPI の支援技術（Orca など）に渡す。
//!
//! 主な機能
//! - Engine の要素を AccessKit の木に直す
//! - 支援技術からの押下、値の増減、文字の入力を Engine に渡す
//!
//! 支援技術がつながっていない間は、読み上げ情報を作らない。

use accesskit::{Action, ActionData, ActionRequest, Affine, Node, NodeId, Rect, TreeUpdate};
use accesskit::{Live as NativeLive, Role as NativeRole, Toggled, TreeId, TreeInfo};
use accesskit_winit::{Adapter, WindowEvent as Request};
use velix_engine::EditCommand;
use velix_platform::{Checked, Live, Role, SemanticsNode};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::Window;

use super::Signal;
use super::screen::Screen;

/// ウィンドウ全体。Engine の番号は1から始まる。
const ROOT: NodeId = NodeId(0);
/// ホストが重ねて描く説明。JS の安全な整数より大きいので、Engine の番号とは重ならない。
const STATUS: NodeId = NodeId(u64::MAX);

/// 支援技術との接続と、最後に渡した内容。
pub struct Accessibility {
	adapter: Adapter,
	last: Option<Snapshot>,
}

/// 木を作るのに使う値。同じなら渡し直さない。
#[derive(PartialEq)]
pub struct Snapshot {
	pub nodes: Vec<SemanticsNode>,
	pub status: Option<String>,
	pub title: String,
	pub scale: f64,
}

impl Accessibility {
	/// 接続を用意する。ウィンドウを表示する前に呼ぶ。
	pub fn new(
		event_loop: &ActiveEventLoop,
		window: &Window,
		proxy: EventLoopProxy<Signal>,
	) -> Self {
		Self {
			adapter: Adapter::with_event_loop_proxy(event_loop, window, proxy),
			last: None,
		}
	}

	/// 支援技術がつながっているときだけ、変わった内容を渡す。
	fn update(&mut self, read: impl FnOnce() -> Snapshot) {
		let last = &mut self.last;

		self.adapter.update_if_active(|| {
			let snapshot = read();
			// 動きのある画面では毎回描くので、同じ内容の木は作り直さない。
			let update = if last.as_ref() == Some(&snapshot) {
				unchanged(&snapshot)
			} else {
				tree(&snapshot)
			};

			*last = Some(snapshot);
			update
		});
	}
}

impl Screen {
	/// ウィンドウの出来事を、支援技術との接続にも見せる。
	pub fn observe(&mut self, event: &WindowEvent) {
		self.accessibility
			.adapter
			.process_event(&self.window, event);
	}

	/// 支援技術からの問い合わせと操作を処理する。
	pub fn accessibility_event(&mut self, event: Request) {
		match event {
			Request::InitialTreeRequested => {
				self.accessibility.last = None;
				self.sync_accessibility();
			}
			Request::ActionRequested(request) => self.perform(request),
			Request::AccessibilityDeactivated => self.accessibility.last = None,
		}
	}

	/// 描いた後の読み上げ情報を渡す。
	pub fn sync_accessibility(&mut self) {
		let (host, status) = (&self.host, &self.status);
		let (title, scale) = (&self.title, self.scale);

		self.accessibility.update(|| Snapshot {
			nodes: host
				.as_ref()
				.map_or_else(Vec::new, |host| host.engine.semantics()),
			status: status.message().map(str::to_owned),
			title: title.clone(),
			scale,
		});
	}

	/// 支援技術からの操作を Engine に渡す。画面にない要素は Engine が断る。
	fn perform(&mut self, request: ActionRequest) {
		let id = request.target_node.0;

		if [ROOT, STATUS].contains(&request.target_node) {
			return;
		}

		self.drive(|host| match request.action {
			Action::Click | Action::Focus => {
				// 押せる要素へのフォーカスだけの操作は、押下と区別できないので行わない。
				let pressable =
					(host.engine.semantics().iter()).any(|node| node.id == id && node.pressable);

				if request.action == Action::Click || !pressable {
					host.engine.accessibility_activate(id);
				}
			}
			Action::Increment => {
				host.engine.accessibility_adjust(id, true);
			}
			Action::Decrement => {
				host.engine.accessibility_adjust(id, false);
			}
			Action::SetValue => {
				let Some(ActionData::Value(text)) = request.data else {
					return;
				};

				host.engine.accessibility_activate(id);

				if host.engine.focused_input() == Some(id) {
					host.engine.edit(EditCommand::SelectAll);
					host.engine.replace_text(None, &text);
				}
			}
			_ => {}
		});
	}
}

/// フォーカスのある要素を返す。なければウィンドウ全体を返す。
fn focus(snapshot: &Snapshot) -> NodeId {
	(snapshot.nodes.iter())
		.find(|node| node.focused)
		.map_or(ROOT, |node| NodeId(node.id))
}

/// 前と同じことを表す更新を作る。
fn unchanged(snapshot: &Snapshot) -> TreeUpdate {
	TreeUpdate {
		nodes: Vec::new(),
		tree: None,
		tree_id: TreeId::ROOT,
		focus: focus(snapshot),
	}
}

/// 画面全体の木を作る。説明は、アプリの要素より前に読み上げる。
fn tree(snapshot: &Snapshot) -> TreeUpdate {
	let mut root = Node::new(NativeRole::Window);
	let mut nodes = Vec::with_capacity(snapshot.nodes.len() + 2);

	if let Some(message) = &snapshot.status {
		let mut node = Node::new(NativeRole::Status);

		node.set_label(message.as_str());
		node.set_live(NativeLive::Polite);
		nodes.push((STATUS, node));
	}

	nodes.extend((snapshot.nodes.iter()).map(|node| (NodeId(node.id), element(node))));

	let children: Vec<_> = nodes.iter().map(|(id, _)| *id).collect();

	root.set_label(snapshot.title.as_str());
	root.set_children(children);
	// Engine の座標は論理ピクセルなので、物理ピクセルへの倍率を付ける。
	root.set_transform(Affine::scale(snapshot.scale));
	nodes.push((ROOT, root));

	TreeUpdate {
		nodes,
		tree: Some(TreeInfo::new(ROOT)),
		tree_id: TreeId::ROOT,
		focus: focus(snapshot),
	}
}

/// 要素を1つ直す。
fn element(node: &SemanticsNode) -> Node {
	let mut native = Node::new(role(node));
	let bounds = node.bounds;

	native.set_bounds(Rect::new(
		bounds.x.into(),
		bounds.y.into(),
		bounds.right().into(),
		bounds.bottom().into(),
	));

	// AccessKit は、文字だけの要素の内容を値として読む。
	if node.role == Role::Text {
		native.set_value(node.label.as_str());
	} else {
		native.set_label(node.label.as_str());

		if let Some(value) = &node.value {
			native.set_value(value.as_str());
		}
	}

	if node.disabled {
		native.set_disabled();
	} else {
		add_actions(&mut native, node);
	}

	set_state(&mut native, node);
	native
}

/// 支援技術から行える操作を付ける。
fn add_actions(native: &mut Node, node: &SemanticsNode) {
	if node.pressable {
		native.add_action(Action::Click);
	}

	match node.role {
		Role::TextInput => {
			native.add_action(Action::Focus);
			native.add_action(Action::SetValue);
		}
		Role::Slider => {
			native.add_action(Action::Focus);
			native.add_action(Action::Increment);
			native.add_action(Action::Decrement);
		}
		_ => {}
	}
}

/// 役割に加えて伝える状態を付ける。
fn set_state(native: &mut Node, node: &SemanticsNode) {
	let state = &node.state;

	if let Some(checked) = state.checked {
		native.set_toggled(match checked {
			Checked::False => Toggled::False,
			Checked::True => Toggled::True,
			Checked::Mixed => Toggled::Mixed,
		});
	}

	if let Some(selected) = state.selected {
		native.set_selected(selected);
	}

	if let Some(expanded) = state.expanded {
		native.set_expanded(expanded);
	}

	if let Some(level) = state.level {
		native.set_level(level.into());
	}

	if let Some(range) = state.range {
		native.set_min_numeric_value(range.min.into());
		native.set_max_numeric_value(range.max.into());

		if let Some(now) = range.now {
			native.set_numeric_value(now.into());
		}
	}

	if let Some(description) = &state.description {
		native.set_description(description.as_str());
	}

	match state.live {
		Live::Off => {}
		Live::Polite => native.set_live(NativeLive::Polite),
		Live::Assertive => native.set_live(NativeLive::Assertive),
	}
}

/// 役割を直す。
fn role(node: &SemanticsNode) -> NativeRole {
	match node.role {
		Role::Button => NativeRole::Button,
		Role::TextInput if node.state.multiline => NativeRole::MultilineTextInput,
		Role::TextInput => NativeRole::TextInput,
		Role::Text => NativeRole::Label,
		Role::Image => NativeRole::Image,
		Role::Link => NativeRole::Link,
		Role::Heading => NativeRole::Heading,
		Role::Checkbox => NativeRole::CheckBox,
		Role::Radio => NativeRole::RadioButton,
		Role::Switch => NativeRole::Switch,
		Role::Tab => NativeRole::Tab,
		Role::Slider => NativeRole::Slider,
		Role::ProgressBar => NativeRole::ProgressIndicator,
		Role::Dialog => NativeRole::Dialog,
		Role::TabList => NativeRole::TabList,
	}
}
