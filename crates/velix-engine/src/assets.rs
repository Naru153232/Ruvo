//! アプリの画像とフォントを受け取り、画像の読み込みをホストに頼む。

use std::path::Path;

use velix_platform::{JsEngine, LogLevel, NodeId, Platform, TextSystem};
use velix_protocol::{ASSET_PREFIX, Asset};

use crate::engine::Engine;
use crate::tree::ImageState;

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 届いたファイルを反映する。中身が変わった画像は読み直す。
	pub(crate) fn apply_assets(&mut self, assets: Vec<Asset>, removed: &[String]) {
		for id in removed {
			// 表示中の画像はホストが画素を持っているので、要素が消えるまで残る。
			self.assets.remove(id);
		}

		for Asset { id, data } in assets {
			if is_font(&id) {
				if let Err(error) = self.add_font(data) {
					let message = format!("フォントを読み込めません: {id}: {error}");

					self.platform.log(LogLevel::Error, &message);
				}
			} else if self.assets.get(&id) != Some(&data) {
				let source = format!("{ASSET_PREFIX}{id}");

				self.assets.insert(id, data);
				self.reload_images(&source);
			}
		}
	}

	/// 書体を加え、すべての文字を配置し直す。
	pub(crate) fn add_font(&mut self, bytes: Vec<u8>) -> Result<Vec<String>, String> {
		let names = self.text.register_font(bytes)?;

		for node in self.tree.nodes.values_mut() {
			node.layout.cache = Default::default();
		}

		self.tree.needs_layout = true;
		Ok(names)
	}

	/// 同じ画像を使うすべての要素で、読み込みをやり直す。
	fn reload_images(&mut self, source: &str) {
		let users = self.tree.nodes.iter_mut().filter_map(|(id, node)| {
			let image = node.element_mut()?.image.as_ref()?;

			(image.source == source).then_some(*id)
		});

		for node in users.collect::<Vec<_>>() {
			self.start_image(node, Some(source));
		}
	}

	/// `src` が変わったときに読み込む。同じ値なら何もしない。
	pub(crate) fn load_image(&mut self, node: NodeId, source: Option<&str>) {
		let element = self.tree.get_mut(node).and_then(|node| node.element_mut());
		let current = element.and_then(|element| element.image.as_ref());

		if current.map(|image| &*image.source) != source {
			self.start_image(node, source);
		}
	}

	/// 前の画像を解放し、新しい画像の読み込みをホストに頼む。
	fn start_image(&mut self, node: NodeId, source: Option<&str>) {
		let Some(element) = self.tree.get_mut(node).and_then(|node| node.element_mut()) else {
			return;
		};

		if let Some(old) = element.image.take() {
			self.platform.release_image(old.id);
		}

		let Some(source) = source else {
			return;
		};
		let id = self.next_image;

		self.next_image += 1;
		element.image = Some(ImageState {
			id,
			source: source.to_owned(),
			size: None,
		});

		// 期限切れや別の撮影の名前は外部の URL として読み込まない。
		if source.starts_with("velix-photo:") {
			if let Some(frame) = self.camera.frame(source) {
				self.platform.load_camera_image(id, frame);
			}

			return;
		}

		let Some(asset) = source.strip_prefix(ASSET_PREFIX) else {
			return self.platform.load_image(id, source);
		};
		let problem = match self.assets.get(asset) {
			Some(data) if self.platform.load_image_data(id, data) => return,
			Some(_) => "この形式には対応していません",
			None => "ファイルが届いていません",
		};
		let message = format!("画像を読み込めません: {asset}: {problem}");

		self.platform.log(LogLevel::Error, &message);
	}

	/// 読み込んだ画像の大きさを記録する。
	pub(crate) fn image_loaded(
		&mut self,
		id: u64,
		result: Result<velix_platform::Size, String>,
	) -> bool {
		let owner = self.tree.nodes.iter_mut().find_map(|(node, value)| {
			let image = value.element_mut()?.image.as_mut()?;

			(image.id == id).then_some((*node, image))
		});
		let Some((node, image)) = owner else {
			self.platform.release_image(id);
			return true;
		};

		match result {
			Ok(size) => {
				image.size = Some(size);
				self.tree.mark_layout(node);
			}
			Err(error) => {
				// 一時画像の名前やブラウザの URL が失敗理由に入っていても出力しない。
				let message = if image.source.starts_with("blob:")
					|| image.source.starts_with("velix-photo:")
				{
					"一時画像を読み込めません".to_owned()
				} else {
					format!("画像を読み込めません: {}: {error}", image.source)
				};

				self.platform.log(LogLevel::Error, &message);
			}
		}

		true
	}
}

/// ファイル名がフォントのものかを返す。
fn is_font(id: &str) -> bool {
	let extension = Path::new(id).extension().unwrap_or_default();

	["ttf", "otf", "ttc"]
		.iter()
		.any(|font| extension.eq_ignore_ascii_case(font))
}
