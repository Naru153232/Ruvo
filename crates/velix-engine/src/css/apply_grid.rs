//! Gridのプロパティと、行と列をまとめて揃える省略形。

use std::rc::Rc;

use super::apply::{Applied, Context, keyword, single};
use super::apply_box::{ALIGN, JUSTIFY};
use super::grid::*;
use super::style::{Align, LayoutStyle, Style};
use super::token::Tok;

/// `justify-items` などで、`ALIGN` に加えて使える値。
const SIDES: &[(&str, Align)] = &[("left", Align::Start), ("right", Align::End)];

/// このファイルが扱うプロパティなら反映する。
pub fn apply(style: &mut Style, name: &str, value: &[Tok], cx: &Context<'_>) -> Option<Applied> {
	let layout = &mut style.layout;
	let done = match name {
		"grid-template-columns" => template(value, cx).map(|list| grid(layout).columns = list),
		"grid-template-rows" => template(value, cx).map(|list| grid(layout).rows = list),
		"grid-auto-columns" => auto_tracks(value, cx).map(|list| grid(layout).auto_columns = list),
		"grid-auto-rows" => auto_tracks(value, cx).map(|list| grid(layout).auto_rows = list),
		"grid-auto-flow" => flow(value).map(|(column, dense)| {
			let grid = grid(layout);
			(grid.column_flow, grid.dense) = (column, dense);
		}),
		"grid-column" => lines(value, cx).map(|lines: [_; 2]| layout.grid_column = lines),
		"grid-row" => lines(value, cx).map(|lines: [_; 2]| layout.grid_row = lines),
		"grid-area" => lines(value, cx).map(|[row, column, row_end, column_end]| {
			layout.grid_row = [row, row_end];
			layout.grid_column = [column, column_end];
		}),
		"grid-column-start" => line(value, cx).map(|line| layout.grid_column[0] = line),
		"grid-column-end" => line(value, cx).map(|line| layout.grid_column[1] = line),
		"grid-row-start" => line(value, cx).map(|line| layout.grid_row[0] = line),
		"grid-row-end" => line(value, cx).map(|line| layout.grid_row[1] = line),
		"justify-items" => justify(value).map(|align| layout.justify_items = align),
		"justify-self" => optional(value, justify).map(|align| layout.justify_self = align),
		"place-items" => both(value).and_then(|(align, across)| {
			layout.align_items = keyword(align, ALIGN)?;
			layout.justify_items = justify(across)?;
			Some(())
		}),
		"place-self" => both(value).and_then(|(align, across)| {
			layout.align_self = optional(align, |value| keyword(value, ALIGN))?;
			layout.justify_self = optional(across, justify)?;
			Some(())
		}),
		"place-content" => both(value).and_then(|(align, across)| {
			layout.align_content = keyword(align, JUSTIFY)?;
			layout.justify_content = keyword(across, JUSTIFY)?;
			Some(())
		}),
		_ => return None,
	};
	Some(done.into())
}

/// 書き換えられるGridの指定を返す。
fn grid(layout: &mut LayoutStyle) -> &mut GridStyle {
	Rc::make_mut(layout.grid.get_or_insert_default())
}

/// 横の揃え方を読む。
fn justify(value: &[Tok]) -> Option<Align> {
	keyword(value, ALIGN).or_else(|| keyword(value, SIDES))
}

/// `auto` を `None` として、揃え方を読む。
fn optional(value: &[Tok], read: fn(&[Tok]) -> Option<Align>) -> Option<Option<Align>> {
	match value {
		[token] if token.is("auto") => Some(None),
		_ => read(value).map(Some),
	}
}

/// 縦と横の値に分ける。1つだけなら両方に使う。
fn both(value: &[Tok]) -> Option<(&[Tok], &[Tok])> {
	match value.len() {
		1 => Some((value, value)),
		2 => Some(value.split_at(1)),
		_ => None,
	}
}

/// `grid-auto-flow` を、縦に並べるかと、空きを埋めるかの組にする。
fn flow(value: &[Tok]) -> Option<(bool, bool)> {
	let (mut column, mut dense) = (None, false);

	for token in value {
		match token.ident()? {
			"row" if column.is_none() => column = Some(false),
			"column" if column.is_none() => column = Some(true),
			"dense" if !dense => dense = true,
			_ => return None,
		}
	}

	Some((column.unwrap_or(false), dense))
}

/// 列か行の一覧を読む。
fn template(value: &[Tok], cx: &Context<'_>) -> Option<TrackList> {
	let mut list = TrackList::default();

	if single(value).is_some_and(|token| token.is("none")) {
		return Some(list);
	}

	for token in value {
		let Tok::Func(name, args) = token else {
			list.tracks.push(track(token, cx)?);
			continue;
		};

		if &**name != "repeat" {
			list.tracks.push(track(token, cx)?);
			continue;
		}

		let [count, Tok::Comma, tracks @ ..] = &args[..] else {
			return None;
		};
		let tracks = auto_tracks(tracks, cx)?;

		if count.is("auto-fill") || count.is("auto-fit") {
			let repeat = AutoRepeat {
				at: list.tracks.len(),
				tracks,
				fit: count.is("auto-fit"),
			};

			if list.repeat.replace(repeat).is_some() {
				return None;
			}

			continue;
		}

		let count = positive_integer(count, cx)?.min(MAX_TRACKS);
		let room = MAX_TRACKS.saturating_sub(list.tracks.len());
		let repeated = tracks.iter().cycle().take(count * tracks.len());
		list.tracks.extend(repeated.take(room));
	}

	list.tracks.truncate(MAX_TRACKS);

	if let Some(repeat) = &mut list.repeat {
		// 切り詰めた一覧の外に挿入しないようにする。
		repeat.at = repeat.at.min(list.tracks.len());
	}

	// 繰り返す回数を決められるように、中身で決まる大きさとは組み合わせられない。
	let fixed = |tracks: &[TrackSize]| tracks.iter().all(TrackSize::is_fixed);
	let valid =
		(list.repeat.as_ref()).is_none_or(|repeat| fixed(&repeat.tracks) && fixed(&list.tracks));
	(valid && !value.is_empty()).then_some(list)
}

/// 繰り返しを含まない、1つ以上の大きさを読む。
fn auto_tracks(value: &[Tok], cx: &Context<'_>) -> Option<Vec<TrackSize>> {
	let tracks: Vec<_> = value
		.iter()
		.map(|token| track(token, cx))
		.collect::<Option<_>>()?;
	(1..=MAX_TRACKS).contains(&tracks.len()).then_some(tracks)
}

/// 列か行の大きさを1つ読む。
fn track(token: &Tok, cx: &Context<'_>) -> Option<TrackSize> {
	if let Tok::Func(name, args) = token {
		match (&**name, &args[..]) {
			("minmax", [min, Tok::Comma, max]) => {
				let min = breadth(min, cx).filter(|min| !matches!(min, Breadth::Flex(_)))?;
				return Some(TrackSize {
					min,
					max: breadth(max, cx)?,
					limit: None,
				});
			}
			("fit-content", [limit]) => {
				return Some(TrackSize {
					min: Breadth::Auto,
					max: Breadth::MaxContent,
					limit: Some(cx.positive(limit)?),
				});
			}
			_ => {}
		}
	}

	Some(match breadth(token, cx)? {
		// 中身より小さくしないために、最小は `auto` にする。
		max @ Breadth::Flex(_) => TrackSize {
			min: Breadth::Auto,
			max,
			limit: None,
		},
		size => TrackSize::same(size),
	})
}

/// 大きさの片方の端を読む。
fn breadth(token: &Tok, cx: &Context<'_>) -> Option<Breadth> {
	match token {
		Tok::Dim(factor, unit) if &**unit == "fr" => {
			(factor.is_finite() && *factor >= 0.0).then_some(Breadth::Flex(*factor))
		}
		token if token.is("auto") => Some(Breadth::Auto),
		token if token.is("min-content") => Some(Breadth::MinContent),
		token if token.is("max-content") => Some(Breadth::MaxContent),
		token => cx.positive(token).map(Breadth::Fixed),
	}
}

/// 0でない整数を読む。
fn integer(token: &Tok, cx: &Context<'_>) -> Option<i32> {
	let value = cx.units.number(token)?;
	(value.fract() == 0.0 && value != 0.0).then_some(value as i32)
}

/// 1以上の整数を読む。
fn positive_integer(token: &Tok, cx: &Context<'_>) -> Option<usize> {
	usize::try_from(integer(token, cx)?).ok()
}

/// `/` で区切った線を読む。書かれていない線は `auto` にする。
fn lines<const N: usize>(value: &[Tok], cx: &Context<'_>) -> Option<[GridLine; N]> {
	let mut lines = [GridLine::Auto; N];

	for (index, part) in value.split(|token| *token == Tok::Delim('/')).enumerate() {
		*lines.get_mut(index)? = line(part, cx)?;
	}

	Some(lines)
}

/// `auto`、線の番号、`span 2` のどれかを読む。
fn line(value: &[Tok], cx: &Context<'_>) -> Option<GridLine> {
	let limit = MAX_TRACKS as i32;
	match value {
		[token] if token.is("auto") => Some(GridLine::Auto),
		[token] => Some(GridLine::Line(integer(token, cx)?.clamp(-limit, limit))),
		[span, count] | [count, span] if span.is("span") => {
			let count = positive_integer(count, cx)?.min(MAX_TRACKS);
			Some(GridLine::Span(count as u16))
		}
		_ => None,
	}
}
