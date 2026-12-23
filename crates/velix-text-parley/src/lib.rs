//! Parleyで [`TextSystem`] を実装する。
//!
//! フォントは、macOSとiOSではCore Text、Androidでは `/system/etc/fonts.xml`、Linuxでは
//! fontconfig、WindowsではDirectWriteの一覧から探す。[`TextSystem::register_font`] で足した
//! フォントは、名前で選べるほか、OSのフォントにない文字を表示する候補にもなる。

mod result;

use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;

use parley::fontique::{Blob, Script};
use parley::{
	Alignment, AlignmentOptions, FontContext, FontFamily, FontStyle, FontWeight, GenericFamily,
	Language, Layout, LayoutContext, LineHeight, TextStyle as ParleyStyle, TextWrapMode,
	WhiteSpaceCollapse,
};
use velix_platform::{Color, Paragraph, Point, TextAlign, TextLayout, TextSystem};

use result::ParleyLayout;

/// 足したフォントを、OSのフォントにない文字の候補にする文字体系。
const FALLBACK_SCRIPTS: [&[u8; 4]; 8] = [
	b"Latn", b"Hira", b"Kana", b"Hani", b"Hang", b"Cyrl", b"Grek", b"Zyyy",
];

/// フォントの一覧と、配置に使う作業領域。
pub struct ParleyText {
	fonts: FontContext,
	context: LayoutContext<Color>,
	/// 漢字の字形を選ぶ言語。
	language: Option<Language>,
}

impl Default for ParleyText {
	/// [`Self::new`] と同じ。
	fn default() -> Self {
		Self::new()
	}
}

impl ParleyText {
	/// OSのフォントを使えるようにする。
	pub fn new() -> Self {
		Self {
			fonts: FontContext::new(),
			context: LayoutContext::new(),
			language: None,
		}
	}

	/// OSの言語を伝える。例: `ja-JP`。かなのない漢字だけの文字列の、字形の選び方に使う。
	pub fn set_language(&mut self, language: &str) {
		self.language = Language::parse(language).ok();
	}

	/// 段落の言語を返す。かなを含むなら、OSの言語によらず日本語とみなす。
	fn language_of(&self, text: &str) -> Option<Language> {
		let is_kana = |character| matches!(character, '\u{3041}'..='\u{30ff}');

		match text.contains(is_kana) {
			true => Language::parse("ja").ok(),
			false => self.language,
		}
	}

	/// 段落を字形にする。行にはまだ分けない。
	fn shape(&mut self, paragraph: &Paragraph) -> Layout<Color> {
		let text: String = paragraph.spans.iter().map(|span| &*span.text).collect();
		let language = self.language_of(&text);
		let mut builder = self.context.style_run_builder(&mut self.fonts, 1.0, false);
		let mut start = 0;

		for span in &paragraph.spans {
			let style = &span.style;
			let index = builder.push_style(
				ParleyStyle {
					font_family: FontFamily::Source(Cow::Borrowed(&style.family)),
					font_size: style.size,
					font_style: match style.italic {
						true => FontStyle::Italic,
						false => FontStyle::Normal,
					},
					font_weight: FontWeight::new(style.weight.into()),
					locale: language,
					brush: style.color,
					has_underline: style.underline,
					has_strikethrough: style.strikethrough,
					line_height: match style.line_height {
						Some(height) => LineHeight::Absolute(height),
						None => LineHeight::NORMAL,
					},
					letter_spacing: style.letter_spacing,
					text_wrap_mode: match paragraph.wrap {
						true => TextWrapMode::Wrap,
						false => TextWrapMode::NoWrap,
					},
					// 空白はEngineがまとめている。
					white_space_collapse: WhiteSpaceCollapse::Preserve,
					..ParleyStyle::default()
				},
				None,
			);
			let end = start + span.text.len();

			builder.push_style_run(index, start..end);
			start = end;
		}

		builder.build(text)
	}

	/// 行に分けて揃える。
	fn arrange(&mut self, paragraph: &Paragraph, max_width: Option<f32>) -> Layout<Color> {
		let mut layout = self.shape(paragraph);
		// 幅の計算の誤差で、収まるはずの行が折り返すのを防ぐ。
		let width = max_width.map(|width| width + 0.01);
		let alignment = match paragraph.align {
			TextAlign::Start => Alignment::Start,
			TextAlign::Center => Alignment::Center,
			TextAlign::End => Alignment::End,
			TextAlign::Justify => Alignment::Justify,
		};

		// Parley は改行位置を決めるときに、その時点の行揃えを反映する。
		layout.set_alignment(alignment, AlignmentOptions::default());
		layout.break_all_lines(width);
		layout
	}

	/// 収まらない段落の末尾を「…」に置き換える。
	fn truncate(&mut self, paragraph: &Paragraph, full: &Layout<Color>, width: f32) -> Paragraph {
		let last = paragraph.spans.last().map(|span| span.style.clone());
		let mut mark = paragraph.clone();

		mark.spans = vec![velix_platform::Span {
			text: "…".to_owned(),
			style: last.unwrap_or_default(),
		}];
		let room = (width - self.arrange(&mark, None).width()).max(0.0);
		let full = ParleyLayout::new(full.clone(), 0);
		let mut end = full.offset_at(Point { x: room, y: 0.0 });
		// 一番近い境界は右側かもしれないので、収まるまで1文字ずつ戻す。
		let text: String = paragraph.spans.iter().map(|span| &*span.text).collect();

		while end > 0 && full.caret(end).x > room {
			end = text[..end]
				.char_indices()
				.next_back()
				.map_or(0, |(index, _)| index);
		}

		let mut result = paragraph.clone();
		let mut start = 0;

		for span in &mut result.spans {
			let length = span.text.len();
			let keep: Range<usize> = 0..end.saturating_sub(start).min(length);

			span.text.truncate(keep.end);
			start += length;
		}

		result.spans.extend(mark.spans);
		result
	}
}

impl TextSystem for ParleyText {
	/// 段落を配置する。
	fn layout(&mut self, paragraph: &Paragraph, max_width: Option<f32>) -> Rc<dyn TextLayout> {
		let layout = self.arrange(paragraph, max_width);
		let length = paragraph.spans.iter().map(|span| span.text.len()).sum();

		if let Some(width) = max_width.filter(|_| paragraph.ellipsis)
			&& layout.width() > width + 0.01
		{
			let shorter = self.truncate(paragraph, &layout, width);

			return Rc::new(ParleyLayout::new(self.arrange(&shorter, max_width), length));
		}

		Rc::new(ParleyLayout::new(layout, length))
	}

	/// フォントを足し、書体の名前を返す。
	fn register_font(&mut self, bytes: Vec<u8>) -> Result<Vec<String>, String> {
		let collection = &mut self.fonts.collection;
		let added = collection.register_fonts(Blob::from(bytes), None);

		if added.is_empty() {
			return Err("フォントとして読めません".to_owned());
		}

		let families: Vec<_> = added.iter().map(|(family, _)| *family).collect();

		for script in FALLBACK_SCRIPTS {
			let script = Script::from_bytes(*script);

			collection.append_fallbacks(script, families.iter().copied());
		}

		for generic in [GenericFamily::SansSerif, GenericFamily::SystemUi] {
			collection.append_generic_families(generic, families.iter().copied());
		}

		let mut names = Vec::new();

		for family in families {
			names.extend(collection.family_name(family).map(str::to_owned));
		}

		Ok(names)
	}

	/// 読み込んだフォントファイルのうち、使っていないものを手放す。
	fn trim(&mut self) {
		self.fonts.source_cache.prune(0, true);
		self.context = LayoutContext::new();
	}
}
