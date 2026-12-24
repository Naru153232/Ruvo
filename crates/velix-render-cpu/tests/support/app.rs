//! 本物のコンパイラ、JSエンジン、文字の配置を使って、アプリを画面なしで動かす。

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use velix_compiler::Compiler;
use velix_engine::Engine;
use velix_js_quickjs::QuickJsEngine;
use velix_platform::*;
use velix_protocol::EngineMessage;
use velix_text_parley::ParleyText;

/// サンプルのうち、OSの機能がなくても画面が変わるもの。
pub const EXAMPLES: [&str; 6] = [
	"hello",
	"counter",
	"input",
	"motion",
	"navigation",
	"preferences",
];

/// 1フレームの間隔。
const FRAME: Time = 16.0;

/// 終わらない動きを待つのをやめるまでのフレーム数。
const MAX_FRAMES: usize = 120;

/// Engineがホストに頼んだこと。
#[derive(Default)]
struct Requests {
	now: Time,
	frame: bool,
	wake: Option<Time>,
	errors: Vec<String>,
}

/// 頼まれたことを記録するだけのホスト。
pub struct Host(Rc<RefCell<Requests>>);

impl Platform for Host {
	/// OSの機能がないホストとして名乗る。設定のサンプルは、この名前でメモリ上の保存先を選ぶ。
	fn name(&self) -> &str {
		"headless"
	}
	/// 手で進める時計を返す。
	fn now(&self) -> Time {
		self.0.borrow().now
	}
	/// 描画の依頼を記録する。
	fn request_frame(&mut self) {
		self.0.borrow_mut().frame = true;
	}
	/// 時刻の依頼を記録する。
	fn wake_at(&mut self, time: Option<Time>) {
		self.0.borrow_mut().wake = time;
	}
	/// アプリの例外だけを残す。
	fn send(&mut self, message: EngineMessage) {
		if let EngineMessage::Error(_) = message {
			self.0.borrow_mut().errors.push(message.to_json());
		}
	}
	/// 開発者向けの記録は使わない。
	fn log(&mut self, _: LogLevel, _: &str) {}
}

/// 動いているアプリ。
pub struct App {
	pub engine: Engine<Host, QuickJsEngine, ParleyText>,
	requests: Rc<RefCell<Requests>>,
}

impl App {
	/// `root` のアプリを変換して読み込む。
	pub fn load(root: &Path, viewport: Viewport) -> Self {
		let update = Compiler::new(root, "src/App.tsx").build_all().unwrap();
		let requests = Rc::new(RefCell::new(Requests::default()));
		let mut engine = Engine::new(
			Host(requests.clone()),
			QuickJsEngine::new().unwrap(),
			ParleyText::new(),
			viewport,
		)
		.unwrap();

		engine.apply_update(update.into_update(1));

		let errors = requests.borrow().errors.clone();

		assert!(errors.is_empty(), "{errors:?}");

		Self { engine, requests }
	}

	/// リポジトリのサンプルを読み込む。
	pub fn example(name: &str, viewport: Viewport) -> Self {
		let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");

		Self::load(&examples.join(name), viewport)
	}

	/// 頼まれた画面を、動きが止まるまで順に渡す。
	pub fn frames(&mut self, mut draw: impl FnMut(&Scene)) {
		for _ in 0..MAX_FRAMES {
			let now = self.requests.borrow().now + FRAME;

			self.requests.borrow_mut().now = now;

			if self.requests.borrow().wake.is_some_and(|wake| wake <= now) {
				self.requests.borrow_mut().wake = None;
				self.engine.handle(Event::Wake);
			}

			if !std::mem::take(&mut self.requests.borrow_mut().frame) {
				break;
			}

			draw(self.engine.frame());
		}

		let errors = &self.requests.borrow().errors;

		assert!(errors.is_empty(), "{errors:?}");
	}

	/// 今ある操作できる要素を順に押し、画面の中央をスクロールする。操作のたびに画面を渡す。
	pub fn exercise(&mut self, mut draw: impl FnMut(&Scene)) {
		self.frames(&mut draw);

		for index in 0..self.targets().len() {
			// 画面が変わって要素が減ることがある。
			let Some(at) = self.targets().get(index).copied() else {
				break;
			};

			for phase in [PointerPhase::Down, PointerPhase::Up] {
				self.pointer(at, phase);
				self.frames(&mut draw);
			}
		}

		for delta in [40.0, 7.5, -20.0] {
			self.scroll(delta);
			self.frames(&mut draw);
		}
	}

	/// ボタンと入力欄の中央を返す。
	fn targets(&self) -> Vec<Point> {
		let nodes = self.engine.semantics();
		let targets = nodes
			.iter()
			.filter(|node| matches!(node.role, Role::Button | Role::TextInput));

		targets
			.map(|node| Point {
				x: node.bounds.x + node.bounds.width / 2.0,
				y: node.bounds.y + node.bounds.height / 2.0,
			})
			.collect()
	}

	/// 指で触れる、または離す。
	fn pointer(&mut self, at: Point, phase: PointerPhase) {
		self.engine.handle(Event::Pointer(PointerEvent {
			id: 1,
			kind: PointerKind::Touch,
			phase,
			x: at.x,
			y: at.y,
			button: PointerButton::Primary,
			modifiers: Modifiers::default(),
			pen: Default::default(),
		}));
	}

	/// 画面の中央で、下へスクロールする。
	pub fn scroll(&mut self, delta_y: f32) {
		self.engine.handle(Event::Wheel(WheelEvent {
			x: 200.0,
			y: 300.0,
			delta_x: 0.0,
			delta_y,
		}));
	}
}
