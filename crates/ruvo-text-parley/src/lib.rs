//! Parleyで [`TextSystem`] を実装する。
//!
//! フォントは、macOSとiOSではCore Text、Androidでは `/system/etc/fonts.xml`、Linuxでは
//! fontconfig、WindowsではDirectWriteの一覧から探す。[`TextSystem::register_font`] で足した
//! フォントは、名前で選べるほか、OSのフォントにない文字を表示する候補にもなる。

use ruvo_platform::msg;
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
use ruvo_platform::{Color, Paragraph, Span, TextAlign, TextLayout, TextStyle, TextSystem};

use result::{Cut, ELLIPSIS, ParleyLayout, advances, visible_end};

/// 折り返しとタブの幅は互いに影響するので、決まるまで配置し直す。その回数の上限。
const MAX_TAB_PASSES: usize = 8;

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
	///
	/// タブは空白の字形にし、`tabs` にある幅を後ろに足す。足りない分は 0 とみなす。
	fn shape(&mut self, paragraph: &Paragraph, tabs: &[f32]) -> Layout<Color> {
		let text: String = paragraph.spans.iter().map(|span| &*span.text).collect();
		let mut tabs = tabs.iter().copied();
		let language = self.language_of(&text);
		let mut builder = self.context.style_run_builder(&mut self.fonts, 1.0, false);
		let mut start = 0;

		for span in &paragraph.spans {
			let style = &span.style;
			let base = ParleyStyle {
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
			};
			let index = builder.push_style(base.clone(), None);

			for part in span.text.split_inclusive('\t') {
				let end = start + part.len();
				let words_end = end - usize::from(part.ends_with('\t'));

				if start < words_end || part.is_empty() {
					builder.push_style_run(index, start..words_end);
				}

				if words_end < end {
					let tab = ParleyStyle {
						word_spacing: tabs.next().unwrap_or(0.0),
						..base.clone()
					};
					let index = builder.push_style(tab, None);

					builder.push_style_run(index, words_end..end);
				}

				start = end;
			}
		}

		builder.build(text.replace('\t', " "))
	}

	/// 段落を字形にし、行の中の位置に合わせてタブの幅を決める。
	fn shape_with_tabs(&mut self, paragraph: &Paragraph, width: Option<f32>) -> Layout<Color> {
		let mut layout = self.shape(paragraph, &[]);
		let offsets = tab_offsets(paragraph);
		let Some(first) = paragraph.spans.first().filter(|_| !offsets.is_empty()) else {
			return layout;
		};
		let style = paragraph
			.tabs
			.style
			.as_ref()
			.unwrap_or(&first.style)
			.clone();
		let letter_spacing = style.letter_spacing;
		let mut space = paragraph.clone();

		space.spans = vec![Span {
			text: " ".to_owned(),
			style,
		}];
		let mut blank = self.shape(&space, &[]);

		blank.break_all_lines(None);
		let space = blank.full_width() - letter_spacing;
		let mut tabs = vec![0.0; offsets.len()];
		// 折り返さなければ、行の分け方はタブの幅で変わらない。
		let passes = match paragraph.wrap && width.is_some() {
			true => MAX_TAB_PASSES,
			false => 1,
		};

		for _ in 0..passes {
			layout.break_all_lines(width);
			let next = tab_widths(&layout, &offsets, &tabs, |position| {
				(paragraph.tabs.size).end(position, space, letter_spacing)
			});
			let is_settled = (next.iter().zip(&tabs)).all(|(new, old)| (new - old).abs() < 0.01);

			if is_settled {
				break;
			}

			tabs = next;
			layout = self.shape(paragraph, &tabs);
		}

		layout
	}

	/// 行に分けて揃える。
	fn arrange(&mut self, paragraph: &Paragraph, max_width: Option<f32>) -> Layout<Color> {
		// 幅の計算の誤差で、収まるはずの行が折り返すのを防ぐ。
		let width = max_width.map(|width| width + 0.01);
		let mut layout = self.shape_with_tabs(paragraph, width);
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

	/// `lines` 行より後を切り、`ellipsis` なら最後の行の末尾を「…」にする。
	fn clamp(
		&mut self,
		paragraph: &Paragraph,
		full: &Layout<Color>,
		lines: usize,
		max_width: Option<f32>,
	) -> (Paragraph, Vec<Cut>) {
		let text: String = paragraph.spans.iter().map(|span| &*span.text).collect();
		let mut result = paragraph.clone();
		let Some(line) = full.get(lines.saturating_sub(1)) else {
			return (result, Vec::new());
		};
		let range = line.text_range();
		let line_end = visible_end(&text, range.clone());

		if !paragraph.ellipsis {
			result.spans = slice(paragraph, 0..line_end);

			// 空の段落にも、1行の高さと書式を残す。
			if result.spans.is_empty() {
				result.spans = paragraph.spans.iter().take(1).cloned().collect();
				result.spans.iter_mut().for_each(|span| span.text.clear());
			}

			return (result, Vec::new());
		}

		let mut mark = paragraph.clone();

		mark.spans = vec![Span {
			text: ELLIPSIS.to_owned(),
			style: style_before(paragraph, line_end),
		}];
		let width = max_width.unwrap_or(f32::INFINITY);
		let room = (width - self.arrange(&mark, None).width()).max(0.0);
		let mut used = 0.0;
		let mut end = line_end;

		for (start, advance) in advances(&line) {
			used += advance;

			if used > room && start < line_end {
				end = start;
				break;
			}
		}

		let end = range.start + text[range.start..end].trim_end().len();

		result.spans = slice(paragraph, 0..end);
		result.spans.extend(mark.spans);

		(
			result,
			vec![Cut {
				hidden: end..text.len(),
			}],
		)
	}

	/// 収まらない行の末尾を「…」に置き換え、隠した範囲と共に返す。
	fn truncate(
		&mut self,
		paragraph: &Paragraph,
		full: &Layout<Color>,
		width: f32,
	) -> (Paragraph, Vec<Cut>) {
		let text: String = paragraph.spans.iter().map(|span| &*span.text).collect();
		let mut result = paragraph.clone();
		let mut cuts = Vec::new();
		let mut copied = 0;

		result.spans.clear();

		for line in full.lines() {
			let metrics = line.metrics();
			let range = line.text_range();
			let line_end = visible_end(&text, range.clone());

			if metrics.advance - metrics.hanging_advance <= width + 0.01 || line_end == range.start
			{
				continue;
			}

			let mut mark = paragraph.clone();

			mark.spans = vec![Span {
				text: ELLIPSIS.to_owned(),
				style: style_before(paragraph, line_end),
			}];
			let room = (width - self.arrange(&mark, None).width()).max(0.0);
			let mut used = 0.0;
			let mut end = range.start;

			for (start, advance) in advances(&line) {
				end = start;
				used += advance;

				if used > room {
					break;
				}
			}

			result.spans.extend(slice(paragraph, copied..end));
			result.spans.extend(mark.spans);
			cuts.push(Cut {
				hidden: end..line_end,
			});
			copied = line_end;
		}

		result.spans.extend(slice(paragraph, copied..text.len()));
		(result, cuts)
	}
}

/// 段落の中のタブの位置を返す。
fn tab_offsets(paragraph: &Paragraph) -> Vec<usize> {
	let mut offsets = Vec::new();
	let mut start = 0;

	for span in &paragraph.spans {
		offsets.extend(span.text.match_indices('\t').map(|(at, _)| start + at));
		start += span.text.len();
	}

	offsets
}

/// 行に分けた配置から、空白の字形の後ろに足すタブの幅を求める。
///
/// `current` は、今の配置で足してある幅。`tab_end` は、行の中の位置からタブの終わりを返す。
fn tab_widths(
	layout: &Layout<Color>,
	offsets: &[usize],
	current: &[f32],
	tab_end: impl Fn(f32) -> f32,
) -> Vec<f32> {
	let mut widths = current.to_vec();

	for line in layout.lines() {
		let mut position = 0.0;

		for (start, advance) in advances(&line) {
			let Ok(index) = offsets.binary_search(&start) else {
				position += advance;
				continue;
			};
			let end = tab_end(position);

			widths[index] = end - position - (advance - current[index]);
			position = end;
		}
	}

	widths
}

/// 段落の一部を、書式ごとの文字列にする。
fn slice(paragraph: &Paragraph, range: Range<usize>) -> Vec<Span> {
	let mut spans = Vec::new();
	let mut start = 0;

	for span in &paragraph.spans {
		let end = start + span.text.len();
		let from = range.start.max(start);
		let to = range.end.min(end);

		if from < to {
			spans.push(Span {
				text: span.text[from - start..to - start].to_owned(),
				style: span.style.clone(),
			});
		}

		start = end;
	}

	spans
}

/// 位置の直前にある文字の書式を返す。
fn style_before(paragraph: &Paragraph, offset: usize) -> TextStyle {
	let mut end = 0;
	let found = paragraph.spans.iter().find(|span| {
		end += span.text.len();
		offset <= end && !span.text.is_empty()
	});

	found.map(|span| span.style.clone()).unwrap_or_default()
}

impl TextSystem for ParleyText {
	/// 段落を配置する。
	fn layout(&mut self, paragraph: &Paragraph, max_width: Option<f32>) -> Rc<dyn TextLayout> {
		let layout = self.arrange(paragraph, max_width);

		if let Some(lines) = paragraph.max_lines.map(|lines| lines as usize)
			&& layout.len() > lines
		{
			let (shorter, cuts) = self.clamp(paragraph, &layout, lines, max_width);

			return Rc::new(ParleyLayout::new(self.arrange(&shorter, max_width), cuts));
		}

		if let Some(width) = max_width.filter(|_| paragraph.ellipsis)
			&& layout.width() > width + 0.01
		{
			let (shorter, cuts) = self.truncate(paragraph, &layout, width);

			return Rc::new(ParleyLayout::new(self.arrange(&shorter, max_width), cuts));
		}

		Rc::new(ParleyLayout::new(layout, Vec::new()))
	}

	/// フォントを足し、書体の名前を返す。
	fn register_font(&mut self, bytes: Vec<u8>) -> Result<Vec<String>, String> {
		let collection = &mut self.fonts.collection;
		let added = collection.register_fonts(Blob::from(bytes), None);

		if added.is_empty() {
			return Err(msg!("font.unreadable").to_owned());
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
