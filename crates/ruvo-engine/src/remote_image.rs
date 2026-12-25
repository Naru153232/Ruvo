//! `Image` の https の画像を取得し、取得した中身をメモリに残す。
//!
//! 主な機能
//! - 通信の窓口 ([`ServiceRequest::Http`]) での取得と、同じ URL の依頼のまとめ
//! - 同時に取得する数の制限
//! - 最近使った画像の中身の保持（合計の大きさに上限を置く）

use std::collections::{BTreeMap, VecDeque};

use ruvo_platform::{
	DeviceError, HttpRequest, JsEngine, LogLevel, NodeId, Platform, ServiceReply, ServiceRequest,
	TextSystem,
};

use crate::engine::Engine;

/// SDK の依頼と番号が重ならないように、ここより大きい番号を使う。
const FIRST_TOKEN: u64 = 1 << 62;
/// 同時に取得する数。
const IN_FLIGHT: usize = 6;
/// 残す中身の合計の上限。
const CACHE_BYTES: usize = 32 * 1024 * 1024;

/// 取得中の URL と、取得済みの中身。
#[derive(Default)]
pub(crate) struct RemoteImages {
	last: u64,
	loading: BTreeMap<u64, String>,
	waiting: VecDeque<String>,
	/// 後ろほど最近使った中身。
	cache: VecDeque<(String, Vec<u8>)>,
	size: usize,
}

impl RemoteImages {
	/// 画像の取得に使った番号かを返す。
	pub(crate) fn owns(&self, token: u64) -> bool {
		token > FIRST_TOKEN
	}

	/// 残した中身を取り出す。使い終わったら [`Self::keep`] で戻す。
	fn take(&mut self, url: &str) -> Option<Vec<u8>> {
		let index = self.cache.iter().position(|(other, _)| other == url)?;
		let (_, data) = self.cache.remove(index)?;

		self.size -= data.len();
		Some(data)
	}

	/// 中身を最近使ったものとして残し、上限を超えた分は古い順に捨てる。
	fn keep(&mut self, url: String, data: Vec<u8>) {
		self.take(&url);
		self.size += data.len();
		self.cache.push_back((url, data));

		while self.size > CACHE_BYTES {
			let Some((_, old)) = self.cache.pop_front() else {
				break;
			};

			self.size -= old.len();
		}
	}

	/// 残した中身をすべて捨てる。表示中の画像の画素はホストが持つので、画面は変わらない。
	pub(crate) fn forget(&mut self) {
		self.cache = VecDeque::new();
		self.size = 0;
	}

	/// 取得中でも順番待ちでもなければ、順番待ちに加える。
	fn want(&mut self, url: &str) {
		let known = self.loading.values().any(|other| other == url)
			|| self.waiting.iter().any(|other| other == url);

		if !known {
			self.waiting.push_back(url.to_owned());
		}
	}
}

impl<P: Platform, J: JsEngine, T: TextSystem> Engine<P, J, T> {
	/// 残した中身があればすぐに展開し、なければ取得を頼む。
	pub(crate) fn load_remote_image(&mut self, node: NodeId, id: u64, url: &str) {
		let Some(data) = self.remote_images.take(url) else {
			self.remote_images.want(url);
			return self.start_remote_images();
		};

		if !self.platform.load_image_data(id, &data) {
			self.remote_image_failed(url, "This format is not supported");
			self.image_result(id, None);
		}

		self.remote_images.keep(url.to_owned(), data);
		self.tree.mark_layout(node);
	}

	/// 空きがある間、順番待ちの取得を始める。
	fn start_remote_images(&mut self) {
		while self.remote_images.loading.len() < IN_FLIGHT {
			let Some(url) = self.remote_images.waiting.pop_front() else {
				return;
			};
			let request = ServiceRequest::Http(HttpRequest::image(url.clone()));

			self.remote_images.last += 1;
			let token = FIRST_TOKEN + self.remote_images.last;
			let started = request
				.validate()
				.and_then(|()| self.platform.start_service(token, request));

			match started {
				Ok(()) => {
					self.remote_images.loading.insert(token, url);
				}
				Err(_) => self.fail_waiting_images(&url, "Cannot start the download"),
			}
		}
	}

	/// 取得した中身を、同じ URL を待つすべての要素に渡す。
	pub(crate) fn finish_remote_image(
		&mut self,
		token: u64,
		result: Result<ServiceReply, DeviceError>,
	) {
		let Some(url) = self.remote_images.loading.remove(&token) else {
			return;
		};

		match result {
			Ok(ServiceReply::Image(data)) => {
				let mut failed = false;

				for id in self.waiting_images(&url) {
					if !self.platform.load_image_data(id, &data) {
						failed = true;
						self.image_result(id, None);
					}
				}

				if failed {
					self.remote_image_failed(&url, "This format is not supported");
				} else {
					self.remote_images.keep(url, data);
				}
			}
			_ => self.fail_waiting_images(&url, "Cannot download"),
		}

		self.start_remote_images();
	}

	/// この URL の画像がまだ表示されていない要素の、読み込みの番号を集める。
	fn waiting_images(&mut self, url: &str) -> Vec<u64> {
		self.tree
			.nodes
			.values_mut()
			.filter_map(|node| {
				let image = node.element_mut()?.image.as_ref()?;

				(image.source == url && image.shown != Some(image.id)).then_some(image.id)
			})
			.collect()
	}

	/// この URL を待つすべての要素に失敗を知らせる。
	fn fail_waiting_images(&mut self, url: &str, reason: &str) {
		self.remote_image_failed(url, reason);

		for id in self.waiting_images(url) {
			self.image_result(id, None);
		}
	}

	/// 失敗を記録する。URL には秘密の値が含まれることがあるので、問い合わせの部分は出さない。
	fn remote_image_failed(&mut self, url: &str, reason: &str) {
		let shown = url.split('?').next().unwrap_or_default();
		let message = format!("Cannot load the image: {shown}: {reason}");

		self.log(LogLevel::Error, &message);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 残した中身は上限まで持ち、捨てると合計の大きさも 0 に戻る。
	#[test]
	fn kept_data_is_bounded_and_can_be_forgotten() {
		let mut images = RemoteImages::default();

		images.keep("a".to_owned(), vec![0; CACHE_BYTES / 2]);
		images.keep("b".to_owned(), vec![0; CACHE_BYTES / 2]);
		images.keep("c".to_owned(), vec![0; CACHE_BYTES / 2]);
		assert_eq!(images.size, CACHE_BYTES);
		assert!(images.take("a").is_none());

		images.forget();
		assert_eq!(images.size, 0);
		assert!(images.take("c").is_none());
	}
}
