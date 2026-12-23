//! Engine と、iOS で使う部品を組み合わせる。
//!
//! 主な機能
//! - JavaScriptCore、文字の配置、CPU 描画を渡して Engine を作る
//! - 開発サーバーから届いたメッセージの解釈
//! - 1画面分の描画

use std::cell::RefCell;
use std::rc::Rc;

use objc2_foundation::NSLocale;
use objc2_quartz_core::CALayer;
use velix_dev_client::DevLink;
use velix_engine::Engine;
use velix_js_jsc::JscEngine;
use velix_platform::{Event, ScriptError, Viewport};
use velix_protocol::ServerMessage;
use velix_render_cpu::CpuRenderer;
use velix_text_parley::ParleyText;

use super::platform::{IosPlatform, Requests};
use super::surface;

pub type IosEngine = Engine<IosPlatform, JscEngine, ParleyText>;

/// 動いている Engine と描画先。
pub struct Host {
	pub engine: IosEngine,
	requests: Rc<RefCell<Requests>>,
	renderer: CpuRenderer,
}

impl Host {
	/// Engine を作る。SDK が起動時に読むため、画面の大きさは決まっている必要がある。
	pub fn new(viewport: Viewport, link: Option<Rc<DevLink>>) -> Result<Self, ScriptError> {
		let requests = Rc::<RefCell<Requests>>::default();
		let platform = IosPlatform::new(requests.clone(), link);
		let mut text = ParleyText::new();
		// 漢字だけの文字列でも、利用者の言語の字形で表示する。
		if let Some(language) = NSLocale::preferredLanguages().firstObject() {
			text.set_language(&language.to_string());
		}
		let engine = Engine::new(platform, JscEngine::new()?, text, viewport)?;
		Ok(Self {
			engine,
			requests,
			renderer: CpuRenderer::new(),
		})
	}

	/// たまった依頼を取り出す。
	pub fn take_requests(&self) -> Requests {
		self.requests.take()
	}

	/// 頼まれた画像に、読み込めないと答える。
	///
	/// 答えた結果でさらに画像を頼まれることがあるので、なくなるまで続ける。
	pub fn reject_images(&mut self) {
		loop {
			let images = std::mem::take(&mut self.requests.borrow_mut().images);
			if images.is_empty() {
				return;
			}
			for id in images {
				let result = Err("iOS ではまだ画像を読み込めません".to_owned());
				self.engine.handle(Event::ImageLoaded { id, result });
			}
		}
	}

	/// 開発サーバーから届いた更新を適用する。
	pub fn receive(&mut self, json: &str) {
		match ServerMessage::from_json(json) {
			Ok(ServerMessage::Update(update)) => self.engine.apply_update(update),
			Err(error) => eprintln!("[error] 開発サーバーのメッセージを読めません: {error}"),
		}
	}

	/// 今の画面を描いてレイヤーに表示する。
	pub fn draw(&mut self, layer: &CALayer) {
		let frame = self.renderer.draw(self.engine.frame());
		if !surface::present(layer, frame.pixels, frame.width, frame.height) {
			eprintln!(
				"[error] 画面を表示できません（{}x{}）",
				frame.width, frame.height
			);
		}
	}

	/// 作り直せるものを捨てる。
	pub fn release_memory(&mut self) {
		self.engine.handle(Event::MemoryWarning);
		self.renderer.trim();
	}
}
