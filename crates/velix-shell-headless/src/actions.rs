//! 画面サイズ、位置、表示テキストに基づいた自動テスト操作。

use velix_platform::{Point, Role, Viewport};

use crate::{Result, app::App};

/// テスト設定の誤りで巨大な描画領域を作らないよう物理ピクセル数まで検査する。
pub(super) fn viewport(size: &str, scale: &str) -> Result<Viewport> {
	let (width, height) = size
		.split_once('x')
		.ok_or("画面サイズは 800x600 の形で指定してください")?;
	let width: f32 = width.parse()?;
	let height: f32 = height.parse()?;
	let scale: f32 = scale.parse()?;

	if !(1.0..=8192.0).contains(&width)
		|| !(1.0..=8192.0).contains(&height)
		|| !(0.1..=8.0).contains(&scale)
		|| (width * scale).ceil() * (height * scale).ceil() > 16_777_216.0
	{
		return Err(
			"画面の各辺は 1 〜 8192、倍率は 0.1 〜 8、総画素数は 16777216 以下にしてください"
				.into(),
		);
	}

	Ok(Viewport::new(width, height, scale))
}

/// 同名の操作先があるときは任意のボタンを選ばず、テストを失敗させる。
fn press(app: &mut App, label: &str) -> Result<()> {
	let mut matches = app
		.engine
		.semantics()
		.into_iter()
		.filter(|node| matches!(node.role, Role::Button | Role::Tab) && node.label == label);
	let button = matches
		.next()
		.ok_or_else(|| format!("ボタン「{label}」がありません"))?;

	if matches.next().is_some() {
		return Err(
			format!("ボタン「{label}」が複数あります。aria-label を区別してください").into(),
		);
	}

	if !app.engine.accessibility_activate(button.id) {
		return Err(format!("ボタン「{label}」を操作できません").into());
	}

	Ok(())
}

/// `x1,y1,x2,y2` を2つの点にする。
fn segment(value: &str) -> Result<(Point, Point)> {
	let numbers = value
		.split(',')
		.map(str::parse)
		.collect::<std::result::Result<Vec<f32>, _>>()?;
	let [x1, y1, x2, y2] = numbers[..] else {
		return Err("--drag は x1,y1,x2,y2 で指定してください".into());
	};

	if !numbers.iter().all(|number| number.is_finite()) {
		return Err("座標は有限の数値で指定してください".into());
	}

	Ok((Point { x: x1, y: y1 }, Point { x: x2, y: y2 }))
}

/// 順に操作し、各操作後の描画が終了してから次へ進む。
pub(super) fn execute(app: &mut App, arguments: &[String]) -> Result<()> {
	for pair in arguments.chunks(2) {
		let [flag, value] = pair else {
			return Err(format!("{} の値がありません", pair[0]).into());
		};

		match flag.as_str() {
			"--tap" => {
				let (x, y) = value
					.split_once(',')
					.ok_or("--tap は x,y で指定してください")?;
				let point = Point {
					x: x.parse()?,
					y: y.parse()?,
				};

				if !point.x.is_finite() || !point.y.is_finite() {
					return Err("座標は有限の数値で指定してください".into());
				}

				app.tap(point);
			}
			"--drag" => {
				let (from, to) = segment(value)?;

				app.drag(from, to)?;
			}
			"--press" => press(app, value)?,
			"--expect-selected" => {
				let selected = app.engine.selected_text().unwrap_or_default();

				if selected != *value {
					return Err(format!("選択した文字が「{selected}」でした").into());
				}
			}
			"--expect" => {
				if !app
					.engine
					.semantics()
					.iter()
					.any(|node| node.label == *value)
				{
					return Err(format!("期待した表示「{value}」がありません").into());
				}
			}
			_ => return Err(format!("知らない引数です: {flag}").into()),
		}

		app.finish_motion()?;
	}

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 負数や無限大、極端な倍率は描画前に検出する。
	#[test]
	fn restrict_viewport() {
		assert!(viewport("390x844", "3").is_ok());

		for (size, scale) in [
			("0x1", "1"),
			("8192x8192", "2"),
			("1x1", "NaN"),
			("infx8", "1"),
		] {
			assert!(viewport(size, scale).is_err());
		}
	}
}
