//! `filter` と `backdrop-filter` の効果を、描いた画素にかける。
//!
//! 画素はアルファを乗算済みの RGBA8 で、行の間に隙間はない。
//! 範囲の外は、端の画素が続いているものとして扱う。

use velix_platform::{Color, Filter};
use vello_cpu::kurbo::Affine;

/// 1画素のバイト数。
const PIXEL: usize = 4;

/// 変形の、面積から求めた平均の倍率を返す。
fn scale_of(transform: Affine) -> f64 {
	transform.determinant().abs().sqrt()
}

/// 影をずらす長さを、要素の座標から画素の座標に直す。回転と反転も反映する。
fn shift(transform: Affine, x: f32, y: f32) -> (f64, f64) {
	let [a, b, c, d, _, _] = transform.as_coeffs();
	let (x, y) = (f64::from(x), f64::from(y));

	(a * x + c * y, b * x + d * y)
}

/// 効果によって、内容の外側へ広がる最大の画素数を返す。
pub fn reach(filters: &[Filter], transform: Affine) -> f64 {
	let scale = scale_of(transform);

	(filters.iter())
		.map(|filter| match *filter {
			Filter::DropShadow { x, y, blur, .. } => {
				let (across, down) = shift(transform, x, y);

				3.0 * f64::from(blur) * scale + across.abs().max(down.abs())
			}
			_ => f64::from(filter.spread()) * scale,
		})
		.sum::<f64>()
		.ceil()
}

/// 効果を1つかける。`transform` は論理ピクセルから画素への変形。
pub fn apply(pixels: &mut [u8], width: u16, height: u16, filter: &Filter, transform: Affine) {
	let scale = scale_of(transform);
	let size = (usize::from(width), usize::from(height));

	if pixels.len() != size.0 * size.1 * PIXEL || size.0 == 0 || size.1 == 0 {
		return;
	}

	match *filter {
		Filter::Blur(sigma) => blur(pixels, size, sigma * scale as f32),
		Filter::DropShadow { x, y, blur, color } => {
			let (across, down) = shift(transform, x, y);
			let offset = (across.round() as isize, down.round() as isize);

			shadow(pixels, size, offset, blur * scale as f32, color);
		}
		Filter::Matrix(matrix) => recolor(pixels, &matrix),
	}
}

/// ガウスぼかしの重みを返す。中央から両側へ `3σ` まで並べ、合計を1にする。
fn kernel(sigma: f32) -> Vec<f32> {
	let radius = (3.0 * sigma).ceil() as isize;
	let mut weights: Vec<f32> = (-radius..=radius)
		.map(|step| {
			let distance = step as f32;

			(-(distance * distance) / (2.0 * sigma * sigma)).exp()
		})
		.collect();
	let total: f32 = weights.iter().sum();

	for weight in &mut weights {
		*weight /= total;
	}

	weights
}

/// 横と縦の順に、ガウスぼかしをかける。σ は画素の単位。
fn blur(pixels: &mut [u8], (width, height): (usize, usize), sigma: f32) {
	if !sigma.is_finite() || sigma < 0.01 {
		return;
	}

	let weights = kernel(sigma);
	let radius = (weights.len() / 2) as isize;
	let mut across = vec![0.0f32; pixels.len()];

	// 横に混ぜる。
	for y in 0..height {
		let row = y * width;

		for x in 0..width {
			let mut sum = [0.0f32; PIXEL];

			for (step, weight) in weights.iter().enumerate() {
				let from = (x as isize + step as isize - radius).clamp(0, width as isize - 1);
				let at = (row + from as usize) * PIXEL;

				for channel in 0..PIXEL {
					sum[channel] += weight * f32::from(pixels[at + channel]);
				}
			}

			across[(row + x) * PIXEL..(row + x + 1) * PIXEL].copy_from_slice(&sum);
		}
	}

	// 縦に混ぜて、元の領域へ戻す。
	for y in 0..height {
		for x in 0..width {
			let mut sum = [0.0f32; PIXEL];

			for (step, weight) in weights.iter().enumerate() {
				let from = (y as isize + step as isize - radius).clamp(0, height as isize - 1);
				let at = (from as usize * width + x) * PIXEL;

				for channel in 0..PIXEL {
					sum[channel] += weight * across[at + channel];
				}
			}

			let at = (y * width + x) * PIXEL;

			for channel in 0..PIXEL {
				pixels[at + channel] = sum[channel].round().clamp(0.0, 255.0) as u8;
			}
		}
	}
}

/// 内容の形をぼかしてずらした影を、内容の下に重ねる。
fn shadow(
	pixels: &mut [u8],
	(width, height): (usize, usize),
	(dx, dy): (isize, isize),
	sigma: f32,
	color: Color,
) {
	let mut shape = vec![0u8; pixels.len()];

	// 影の形は、内容のアルファだけで決まる。色は後で塗る。
	for y in 0..height {
		for x in 0..width {
			let from = (x as isize - dx, y as isize - dy);

			if from.0 < 0 || from.1 < 0 || from.0 >= width as isize || from.1 >= height as isize {
				continue;
			}

			let source = (from.1 as usize * width + from.0 as usize) * PIXEL;

			shape[(y * width + x) * PIXEL + 3] = pixels[source + 3];
		}
	}

	blur(&mut shape, (width, height), sigma);

	let paint =
		[color.r, color.g, color.b].map(|value| value.clamp(0.0, 1.0) * color.a.clamp(0.0, 1.0));
	let opacity = color.a.clamp(0.0, 1.0);

	for (pixel, cast) in pixels
		.as_chunks_mut::<PIXEL>()
		.0
		.iter_mut()
		.zip(shape.as_chunks::<PIXEL>().0)
	{
		let coverage = f32::from(cast[3]) / 255.0;
		let under = 1.0 - f32::from(pixel[3]) / 255.0;
		let shade = [paint[0], paint[1], paint[2], opacity].map(|value| value * coverage * 255.0);

		for channel in 0..PIXEL {
			let value = f32::from(pixel[channel]) + shade[channel] * under;

			pixel[channel] = value.round().clamp(0.0, 255.0) as u8;
		}
	}
}

/// 4行5列の行列で色を変える。アルファを外してから計算し、また掛ける。
fn recolor(pixels: &mut [u8], matrix: &[f32; 20]) {
	for pixel in pixels.as_chunks_mut::<PIXEL>().0 {
		let alpha = f32::from(pixel[3]) / 255.0;
		let input = match alpha > 0.0 {
			true => [
				f32::from(pixel[0]) / 255.0 / alpha,
				f32::from(pixel[1]) / 255.0 / alpha,
				f32::from(pixel[2]) / 255.0 / alpha,
				alpha,
			],
			false => [0.0; PIXEL],
		};
		let mut output = [0.0f32; PIXEL];

		for (row, value) in output.iter_mut().enumerate() {
			let factors = &matrix[row * 5..row * 5 + 5];

			*value = (factors[0] * input[0]
				+ factors[1] * input[1]
				+ factors[2] * input[2]
				+ factors[3] * input[3]
				+ factors[4])
				.clamp(0.0, 1.0);
		}

		let alpha = output[3];

		for channel in 0..3 {
			pixel[channel] = (output[channel] * alpha * 255.0).round() as u8;
		}

		pixel[3] = (alpha * 255.0).round() as u8;
	}
}
