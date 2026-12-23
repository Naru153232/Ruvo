//! Engine と、macOS で使う部品を組み合わせる。
//!
//! 主な機能
//! - JavaScriptCore、文字の配置、CPU 描画を渡して Engine を作る
//! - 開発サーバーから届いたメッセージの解釈
//! - 画像の受け渡しと、1画面分の描画

use std::cell::RefCell;
use std::rc::Rc;

use objc2_core_foundation::CFRetained;
use objc2_core_graphics::CGImage;
use velix_dev_client::DevLink;
use velix_engine::Engine;
use velix_js_jsc::JscEngine;
use velix_platform::{Event, ImageId, ScriptError, Viewport};
use velix_protocol::ServerMessage;
use velix_render_cpu::CpuRenderer;
use velix_text_parley::ParleyText;

use super::picture::Picture;
use super::platform::{MacPlatform, Requests};
use super::surface;

pub type MacEngine = Engine<MacPlatform, JscEngine, ParleyText>;

/// 動いている Engine と描画先。
pub struct Host {
	pub engine: MacEngine,
	requests: Rc<RefCell<Requests>>,
	renderer: CpuRenderer,
}

impl Host {
	/// Engine を作る。SDK が起動時に読むため、画面の大きさは決まっている必要がある。
	pub fn new(viewport: Viewport, link: Option<Rc<DevLink>>) -> Result<Self, ScriptError> {
		let requests = Rc::<RefCell<Requests>>::default();
		let platform = MacPlatform::new(requests.clone(), link);
		let engine = Engine::new(platform, JscEngine::new()?, ParleyText::new(), viewport)?;
		Ok(Self {
			engine,
			requests,
			renderer: CpuRenderer::default(),
		})
	}

	/// たまった依頼を取り出す。
	pub fn take_requests(&self) -> Requests {
		self.requests.take()
	}

	/// 開発サーバーから届いた更新を適用する。
	pub fn receive(&mut self, json: &str) {
		match ServerMessage::from_json(json) {
			Ok(ServerMessage::Update(update)) => self.engine.apply_update(update),
			Ok(ServerMessage::Diagnostic { message }) => {
				self.requests.borrow_mut().update = Some(message.map_or(Ok(()), Err));
			}
			Err(error) => eprintln!("[error] 開発サーバーのメッセージを読めません: {error}"),
		}
	}

	/// 展開した画像を描画側に渡し、結果を Engine に返す。
	pub fn finish_images(&mut self, images: Vec<(ImageId, Result<Picture, String>)>) {
		for (id, result) in images {
			let result = result.and_then(|picture| {
				self.renderer
					.set_image(id, picture.width, picture.height, &picture.pixels)
					.then_some(picture.size)
					.ok_or_else(|| "画像を描画側に渡せません".to_owned())
			});
			self.engine.handle(Event::ImageLoaded { id, result });
		}
	}

	/// 使わなくなった画像を捨てる。
	pub fn release_images(&mut self, ids: &[ImageId]) {
		for id in ids {
			self.renderer.remove_image(*id);
		}
	}

	/// 今の画面を描く。
	pub fn draw(&mut self) -> Option<CFRetained<CGImage>> {
		let frame = self.renderer.draw(self.engine.snapshot_frame());
		let (width, height) = (frame.width, frame.height);
		let image = surface::image(frame.pixels, width, height);
		if image.is_none() {
			eprintln!("[error] 画面を表示できません（{width}x{height}）");
		}
		image
	}
}
