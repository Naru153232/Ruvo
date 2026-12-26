//! アプリの画像とフォントを受け取り、画像の読み込みをホストに頼む。

use serde_json::json;
use std::collections::BTreeSet;
use std::path::Path;
use std::rc::Rc;

use ruvo_platform::{JsEngine, LogLevel, NodeId, Platform, Size, TextSystem, VectorImage};
use ruvo_protocol::{ASSET_PREFIX, Asset};

use crate::engine::Engine;
use crate::svg;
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
				match self.add_font(data) {
					// `font-family` に書く名前は、ファイル名ではなくフォントの中の名前。
					Ok(names) => {
						let message = format!("Loaded the font: {id}: {}", names.join(", "));

						self.log(LogLevel::Info, &message);
					}
					Err(error) => {
						let message = format!("Cannot load the font: {id}: {error}");

						self.log(LogLevel::Error, &message);
					}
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

		if let Some(old) = self.tree.pictures.remove(source) {
			self.tree.released_images.extend(old.host_images());
			self.start_picture(source.into());
		}
	}

	/// 背景で使う画像を、いま使う指定先に合わせる。使わなくなった画像は手放す。
	pub(crate) fn sync_pictures(&mut self) {
		if !std::mem::take(&mut self.tree.stale_pictures) {
			return;
		}

		let used: BTreeSet<Rc<str>> = (self.tree.nodes.values())
			.flat_map(|node| node.style.paint.background_urls().cloned())
			.collect();
		let released = &mut self.tree.released_images;

		self.tree.pictures.retain(|url, image| {
			let is_used = used.contains(url);

			if !is_used {
				released.extend(image.host_images());
			}

			is_used
		});

		for url in used {
			if !self.tree.pictures.contains_key(&url) {
				self.start_picture(url);
			}
		}
	}

	/// 背景で使う画像の読み込みをホストに頼む。
	fn start_picture(&mut self, url: Rc<str>) {
		let image = ImageState::new(self.next_image, &url);
		let id = image.id;

		self.next_image += 1;
		self.tree.pictures.insert(url.clone(), image);
		self.fetch_image(id, &url);
		self.dirty = true;
	}

	/// 読み込みの番号から、画像と、それを持つ要素を返す。背景の画像は、要素を持たない。
	fn image_mut(&mut self, id: u64) -> Option<(Option<NodeId>, &mut ImageState)> {
		let mut pictures = self.tree.pictures.values_mut();

		if let Some(image) = pictures.find(|image| image.id == id) {
			return Some((None, image));
		}

		self.tree.nodes.iter_mut().find_map(|(node, value)| {
			let image = value.element_mut()?.image.as_mut()?;

			(image.id == id).then_some((Some(*node), image))
		})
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
		element.image = Some(ImageState::new(id, source));
		self.fetch_image(id, source);
		self.tree.mark_layout(node);
	}

	/// 画像の中身を探し、展開をホストに頼む。
	fn fetch_image(&mut self, id: u64, source: &str) {
		// 期限切れや別の撮影の名前は外部の URL として読み込まない。
		if source.starts_with("ruvo-photo:") {
			if let Some(frame) = self.camera.frame(source) {
				self.platform.load_camera_image(id, frame);
			}

			return;
		}

		let Some(asset) = source.strip_prefix(ASSET_PREFIX) else {
			// 自分で画像を取得できないホストは、通信の窓口で取得してから展開する。
			if source.starts_with("https://") && self.platform.service_support().network {
				return self.load_remote_image(id, source);
			}

			return self.platform.load_image(id, source);
		};

		if is_svg(asset)
			&& let Some(data) = self.assets.get(asset)
		{
			let keeps_ratio = svg::file_keeps_ratio(data);

			if let Some((_, image)) = self.image_mut(id) {
				image.keeps_ratio = keeps_ratio;
			}
		}

		if is_svg(asset)
			&& let Some(data) = self.assets.get(asset)
			&& let Some(result) = self.platform.read_svg(data)
		{
			return self.show_vector(id, asset, result);
		}

		let problem = match self.assets.get(asset) {
			Some(data) if self.platform.load_image_data(id, data) => return,
			Some(_) => "This format is not supported",
			None => "The file has not arrived",
		};
		let message = format!("Cannot load the image: {asset}: {problem}");

		self.image_result(id, None);

		self.log(LogLevel::Error, &message);
	}

	/// SVG から作った描画命令を要素に持たせる。描けない部分があれば警告する。
	fn show_vector(&mut self, id: u64, asset: &str, result: Result<VectorImage, String>) {
		let image = match result {
			Ok(image) => image,
			Err(error) => {
				let message = format!("Cannot load the image: {asset}: {error}");

				self.image_result(id, None);
				return self.log(LogLevel::Error, &message);
			}
		};

		if !image.unsupported.is_empty() {
			let names = image.unsupported.join("、");
			let message = format!("Showing without unsupported SVG features: {asset}: {names}");

			self.log(LogLevel::Warn, &message);
		}

		if let Some((node, state)) = self.image_mut(id) {
			let size = image.size;

			state.size = Some(size);
			state.vector = Some(Rc::new(image));
			self.mark_image(node);
			self.image_result(id, Some(size));
		}
	}

	/// 読み込んだ画像の大きさを記録する。
	pub(crate) fn image_loaded(
		&mut self,
		id: u64,
		result: Result<ruvo_platform::Size, String>,
	) -> bool {
		let Some((node, image)) = self.image_mut(id) else {
			self.platform.release_image(id);
			return true;
		};

		match result {
			Ok(size) => {
				let first = image.shown != Some(id);
				let previous = image.shown.replace(id).filter(|shown| *shown != id);

				// `svg` 要素の大きさは属性から決めてあり、ブラウザが丸めた値で変えない。
				if !image.source.is_empty() {
					image.size = Some(size);
				}

				self.mark_image(node);

				if let Some(previous) = previous {
					self.platform.release_image(previous);
				}

				if first {
					self.image_result(id, Some(size));
				}
			}
			Err(error) => {
				// 一時画像の名前やブラウザの URL が失敗理由に入っていても出力しない。
				let message = if image.source.starts_with("blob:")
					|| image.source.starts_with("ruvo-photo:")
				{
					"Cannot load the temporary image".to_owned()
				} else {
					format!("Cannot load the image: {}: {error}", image.source)
				};

				self.log(LogLevel::Error, &message);
				self.image_result(id, None);
			}
		}

		true
	}

	/// 画像が変わったので、要素を配置し直すか、背景を描き直す。
	fn mark_image(&mut self, node: Option<NodeId>) {
		match node {
			Some(node) => self.tree.mark_layout(node),
			None => self.dirty = true,
		}
	}

	/// 読み込みの結果を、次のフレームでアプリに知らせる。コミットの途中で JS を呼ばない。
	pub(crate) fn image_result(&mut self, id: u64, size: Option<Size>) {
		self.image_results.push((id, size));
		self.dirty = true;
	}

	/// ためた結果を、画像を持つ要素に知らせる。差し替えや削除の済んだ画像は捨てる。
	pub(crate) fn emit_image_results(&mut self) {
		for (id, size) in std::mem::take(&mut self.image_results) {
			let owner = self.tree.nodes.iter().find_map(|(node, value)| {
				let image = value.element()?.image.as_ref()?;

				(image.id == id).then_some(*node)
			});
			let Some(node) = owner else {
				continue;
			};

			match size {
				Some(size) => {
					let payload = json!({ "width": size.width, "height": size.height });

					self.emit(node, "load", payload)
				}
				None => self.emit(node, "error", json!({})),
			};
		}
	}
}

/// ファイル名が SVG のものかを返す。
fn is_svg(id: &str) -> bool {
	let extension = Path::new(id).extension().unwrap_or_default();

	extension.eq_ignore_ascii_case("svg")
}

/// ファイル名がフォントのものかを返す。
fn is_font(id: &str) -> bool {
	let extension = Path::new(id).extension().unwrap_or_default();

	["ttf", "otf", "ttc"]
		.iter()
		.any(|font| extension.eq_ignore_ascii_case(font))
}
