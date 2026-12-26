//! Engine と、iOS で使う部品を組み合わせる。
//!
//! 主な機能
//! - JavaScriptCore、文字の配置、CPU 描画を渡して Engine を作る
//! - 開発サーバーから届いたメッセージの解釈
//! - 1画面分の描画

use ruvo_platform::msg;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use objc2_core_foundation::CFRetained;
use objc2_core_graphics::CGImage;
use objc2_foundation::NSLocale;
use objc2_quartz_core::CALayer;
#[cfg(feature = "development")]
use ruvo_dev_client::DevLink;
use ruvo_engine::Engine;
use ruvo_js_jsc::JscEngine;
use ruvo_platform::{Event, ImageId, ScriptError, Viewport};
use ruvo_render_cpu::CpuRenderer;
use ruvo_text_parley::ParleyText;

use super::picture::Picture;
use super::platform::{IosPlatform, Requests};
use super::surface;

pub type IosEngine = Engine<IosPlatform, JscEngine, ParleyText>;

/// 動いている Engine と描画先。
pub struct Host {
	pub engine: IosEngine,
	requests: Rc<RefCell<Requests>>,
	renderer: CpuRenderer,
	/// 別のスレッドで展開している画像。解放した画像の結果を捨てるために使う。
	decoding: HashSet<ImageId>,
}

impl Host {
	/// Engine を作る。SDK が起動時に読むため、画面の大きさは決まっている必要がある。
	pub fn new(
		viewport: Viewport,
		#[cfg(feature = "media")] media: ruvo_media_apple::Players,
		#[cfg(feature = "development")] link: Option<Rc<DevLink>>,
	) -> Result<Self, ScriptError> {
		let requests = Rc::<RefCell<Requests>>::default();
		let platform = IosPlatform::new(
			requests.clone(),
			#[cfg(feature = "media")]
			media,
			#[cfg(feature = "development")]
			link,
		);
		let mut text = ParleyText::new();

		// 漢字だけの文字列でも、利用者の言語の字形で表示する。
		if let Some(language) = NSLocale::preferredLanguages().firstObject() {
			text.set_language(&language.to_string());
			ruvo_platform::message::set_language(&language.to_string());
		}

		#[cfg(feature = "development")]
		let engine = Engine::new(platform, JscEngine::new()?, text, viewport)?;
		#[cfg(not(feature = "development"))]
		let engine = {
			let (script, resources) = read_bundle().map_err(|error| ScriptError {
				message: msg!("app.bundle_read", error),
				..Default::default()
			})?;

			Engine::from_files(
				platform,
				JscEngine::new()?,
				text,
				viewport,
				&script,
				&resources,
			)?
		};

		Ok(Self {
			engine,
			requests,
			renderer: CpuRenderer::new(),
			decoding: HashSet::new(),
		})
	}

	/// 初回起動で画面が操作可能になるまで、通知センターへの設定照会を保留する。
	/// 照会は元の待ち行列に残すので、前面に出る前の中止にも同じ番号を使える。
	pub fn take_requests(&self, active: bool) -> Requests {
		#[cfg(feature = "notifications")]
		if !active {
			let mut ready = self.requests.take();

			self.requests.borrow_mut().notification = ready.notification.take_if(|item| {
				use ruvo_platform::NotificationAction::*;

				// 照会、取り消し、バッジは許可画面を出さないので、前面に出る前でも始める。
				matches!(item.action, Query | Cancel(_) | Badge(_))
			});
			return ready;
		}

		#[cfg(not(feature = "notifications"))]
		let _ = active;

		self.requests.take()
	}

	/// 別のスレッドで展開した結果を受け取る。待つ間に解放された画像は捨てる。
	pub fn image_decoded(&mut self, id: ImageId, result: Result<Picture, String>) {
		if self.decoding.remove(&id) {
			self.requests.borrow_mut().images.push((id, result));
		}
	}

	/// 展開した画像を描画側に渡し、結果を Engine に返す。
	///
	/// 結果を受けて Engine がさらに画像を頼むことがあるので、なくなるまで続ける。
	pub fn deliver_images(&mut self) {
		loop {
			let images = std::mem::take(&mut self.requests.borrow_mut().images);

			if images.is_empty() {
				break;
			}

			for (id, result) in images {
				let result = result.and_then(|picture| {
					let (width, height) = (picture.width, picture.height);
					let size = picture.size();

					self.renderer
						.set_image(id, width, height, picture.pixels)
						.then_some(size)
						.ok_or_else(|| msg!("image.pass").to_owned())
				});

				self.engine.handle(Event::ImageLoaded { id, result });
			}
		}

		let mut requests = self.requests.borrow_mut();

		self.decoding
			.extend(requests.encoded.iter().map(|(id, _)| *id));

		for id in std::mem::take(&mut requests.released) {
			self.decoding.remove(&id);
			self.renderer.remove_image(id);
		}
	}

	/// 今の画面を描き、レイヤーに渡せたかを返す。
	pub fn draw(&mut self, layer: &CALayer) -> bool {
		let scene = self.engine.frame();
		let Some(image) = surface::image(&mut self.renderer, scene) else {
			let (width, height) = CpuRenderer::dimensions(scene);

			eprintln!("[error] {}", msg!("screen.show_size", width, height));
			return false;
		};

		surface::present(layer, &image);
		true
	}

	/// [`Self::draw`] で描いた画面の、OS のガラスより手前の面を描く。ガラスがなければ None。
	pub fn glass_top(&mut self) -> Option<CFRetained<CGImage>> {
		surface::image(&mut self.renderer, self.engine.glass_layer()?)
	}

	/// 作り直せるものを捨てる。
	pub fn release_memory(&mut self) {
		self.engine.handle(Event::MemoryWarning);
		self.release_drawing_buffers();
	}

	/// レイヤーが最後の画像を保持するため、背面で描画用の作業領域を手放せる。
	pub fn release_drawing_buffers(&mut self) {
		self.renderer.trim();
	}
}

/// アプリのリソースだけを読み、作業ディレクトリや外部の設定は参照しない。
#[cfg(not(feature = "development"))]
fn read_bundle() -> std::io::Result<(String, Vec<u8>)> {
	let path = objc2_foundation::NSBundle::mainBundle()
		.resourcePath()
		.ok_or_else(|| std::io::Error::other(msg!("app.no_resources")))?;
	let root = std::path::PathBuf::from(path.to_string());

	Ok((
		std::fs::read_to_string(root.join("application.js"))?,
		std::fs::read(root.join("resources.json"))?,
	))
}
