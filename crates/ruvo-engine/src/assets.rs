//! アプリの画像とフォントを受け取り、画像の読み込みをホストに頼む。

use serde_json::json;
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

use ruvo_platform::{JsEngine, LogLevel, NodeId, Platform, Size, TextSystem, VectorImage};
use ruvo_protocol::{ASSET_PREFIX, Asset};

use crate::engine::Engine;
use crate::svg;
use crate::tree::ImageState;

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 届いたファイルを反映する。中身が変わった画像は読み直す。
	pub(crate) fn apply_assets(&mut self, assets: Vec<Asset>, removed: &[String], full: bool) {
		if full || !removed.is_empty() {
			let active: HashSet<_> = assets.iter().map(|asset| asset.id.as_str()).collect();

			if full {
				// 切断中の削除は差分に出てこないので、再接続時に現行の一覧と照合する。
				self.assets.retain(|id, _| active.contains(id.as_str()));
				self.font_assets.retain(&active);
			} else {
				for id in removed {
					// 差し替えも含むときは、登録に成功するまで旧版を残す。
					if !active.contains(id.as_str()) {
						self.assets.remove(id);
						self.font_assets.remove(id);
					}
				}
			}
		}

		let mut added = false;

		for Asset { id, data } in assets {
			if is_font(&id) {
				match self.font_assets.register(&mut self.text, &id, data) {
					Ok(None) => continue,
					Ok(Some(names)) => {
						added = true;
						let message = format!("Loaded the font: {id}: {}", names.join(", "));

						self.log(LogLevel::Info, &message);
					}
					Err(error) => {
						let message = format!("Cannot load the font: {id}: {error}");

						self.log(LogLevel::Error, &message);
					}
				}
			} else if self.assets.get(&id).is_none_or(|file| **file != data) {
				let source = format!("{ASSET_PREFIX}{id}");

				self.assets.insert(id, data.into());
				self.reload_images(&source);
			}
		}

		// 改名や複数の差し替えもあるので、全件を処理してから一度だけ配置し直す。
		if self.font_assets.release_unused(&mut self.text) || added {
			self.invalidate_fonts();
		}
	}

	/// 書体の変更後は、非表示の要素も古い字形や計測結果を持ち続けない。
	pub(crate) fn invalidate_fonts(&mut self) {
		for node in self.tree.nodes.values_mut() {
			node.layout.runs.clear();
			node.layout.cache = Default::default();
		}

		self.tree.needs_layout = true;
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

		let old = element.image.take();
		let id = self.next_image;

		element.image = source.map(|source| ImageState {
			id,
			source: source.to_owned(),
			size: None,
			vector: None,
			shown: None,
			frame: None,
			keeps_ratio: false,
			title: None,
		});

		if let Some(old) = old {
			self.tree.release_image(old);
		}

		let Some(source) = source else {
			return;
		};

		self.next_image += 1;
		self.tree.image_owners.insert(id, node);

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
				return self.load_remote_image(node, id, source);
			}

			return self.platform.load_image(id, source);
		};

		if is_svg(asset)
			&& let Some(data) = self.assets.get(asset)
			&& let Some(element) = self.tree.get_mut(node).and_then(|node| node.element_mut())
			&& let Some(image) = &mut element.image
		{
			image.keeps_ratio = svg::file_keeps_ratio(data);
		}

		if is_svg(asset)
			&& let Some(data) = self.assets.get(asset)
			&& let Some(result) = self.platform.read_svg(data)
		{
			return self.show_vector(node, id, asset, result);
		}

		let problem = match self.assets.get(asset) {
			Some(data) if self.platform.load_image_asset(id, data) => return,
			Some(_) => "This format is not supported",
			None => "The file has not arrived",
		};
		let message = format!("Cannot load the image: {asset}: {problem}");

		self.image_result(id, None);

		self.log(LogLevel::Error, &message);
	}

	/// SVG から作った描画命令を要素に持たせる。描けない部分があれば警告する。
	fn show_vector(
		&mut self,
		node: NodeId,
		id: u64,
		asset: &str,
		result: Result<VectorImage, String>,
	) {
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

		let element = self.tree.get_mut(node).and_then(|node| node.element_mut());

		if let Some(state) = element.and_then(|element| element.image.as_mut()) {
			let size = image.size;

			state.size = Some(size);
			state.vector = Some(Rc::new(image));
			self.tree.mark_layout(node);
			self.image_result(id, Some(size));
		}
	}

	/// 読み込んだ画像の大きさを記録する。
	pub(crate) fn image_loaded(
		&mut self,
		id: u64,
		result: Result<ruvo_platform::Size, String>,
	) -> bool {
		let owner = self.tree.image_owners.get(&id).copied().and_then(|node| {
			let image = self.tree.get_mut(node)?.element_mut()?.image.as_mut()?;

			Some((node, image))
		});
		let Some((node, image)) = owner else {
			self.platform.release_image(id);
			return true;
		};

		// 次の SVG を待つ間は表示中の古い画像を解放せず、重複した結果だけを捨てる。
		if image.id != id {
			return true;
		}

		match result {
			Ok(size) => {
				let first = image.shown != Some(id);
				let previous = image.shown.replace(id).filter(|shown| *shown != id);

				// `svg` 要素の大きさは属性から決めてあり、ブラウザが丸めた値で変えない。
				if !image.source.is_empty() {
					image.size = Some(size);
				}

				self.tree.mark_layout(node);

				if let Some(previous) = previous {
					self.tree.image_owners.remove(&previous);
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

	/// 読み込みの結果を、次のフレームでアプリに知らせる。コミットの途中で JS を呼ばない。
	pub(crate) fn image_result(&mut self, id: u64, size: Option<Size>) {
		self.image_results.push((id, size));
		self.dirty = true;
	}

	/// ためた結果を、画像を持つ要素に知らせる。差し替えや削除の済んだ画像は捨てる。
	pub(crate) fn emit_image_results(&mut self) {
		for (id, size) in std::mem::take(&mut self.image_results) {
			// 一つ前の通知を受けた JS が、要素を消したり画像を変えたりすることがある。
			let owner = self.tree.image_owners.get(&id).copied().and_then(|node| {
				let image = self.tree.get(node)?.element()?.image.as_ref()?;

				(image.id == id).then_some(node)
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
