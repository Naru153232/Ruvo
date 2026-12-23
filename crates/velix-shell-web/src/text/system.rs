//! ブラウザの計測を使う [`TextSystem`]。

use std::rc::Rc;

use velix_platform::{Paragraph, TextLayout, TextSystem};

use super::lines::{Source, break_lines};
use super::measure::{CachedMeasure, Measure};
use super::query::BrowserLayout;

/// 計測の方法を差し替えられる文字の配置。
pub struct BrowserText<M> {
	measure: Rc<CachedMeasure<M>>,
}

impl<M: Measure> BrowserText<M> {
	/// 計測の方法を決めて作る。
	pub fn new(measure: M) -> Self {
		Self {
			measure: Rc::new(CachedMeasure::new(measure)),
		}
	}
}

impl<M: Measure + 'static> TextSystem for BrowserText<M> {
	/// 段落を行に分ける。結果は計測のキャッシュを共有する。
	fn layout(&mut self, paragraph: &Paragraph, max_width: Option<f32>) -> Rc<dyn TextLayout> {
		let source = Source::new(paragraph);
		let lines = break_lines(&source, &self.measure, max_width);
		Rc::new(BrowserLayout {
			text: source.text,
			paragraph: paragraph.clone(),
			lines,
			measure: self.measure.clone(),
		})
	}

	/// まだ対応していない。ブラウザはフォントに含まれる書体の名前を教えないため。
	fn register_font(&mut self, _bytes: Vec<u8>) -> Result<Vec<String>, String> {
		Err("Web ではフォントの追加にまだ対応していません".to_owned())
	}

	/// 計測結果を捨てる。
	fn trim(&mut self) {
		self.measure.clear();
	}
}
