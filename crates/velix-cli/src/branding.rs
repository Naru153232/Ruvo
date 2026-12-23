//! 配布版に入れるアプリのアイコンと起動画面を、設定から読み取って確かめる。
//!
//! 設定がなければ何も足さず、各 OS の標準のアイコンと空の起動画面のままにする。

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use crate::config::Config;

/// 読み込む画像の大きさの上限。
const MAX_BYTES: u64 = 10 * 1024 * 1024;
/// アイコンに必要な一辺の画素数。
const MIN_ICON: u32 = 192;

/// 確かめ終えた素材。
#[derive(Debug, Default)]
pub struct Branding {
	pub icon: Option<PathBuf>,
	pub splash: Option<Splash>,
}

/// 起動画面の内容。画像は 3 倍の解像度として中央に置く。
#[derive(Debug)]
pub struct Splash {
	pub image: Option<PathBuf>,
	/// `#RRGGBB` の形の背景色。
	pub color: String,
}

impl Branding {
	/// ビルドを始める前に、画像の場所と形式、色の書き方を確かめる。
	pub fn resolve(root: &Path, config: &Config) -> Result<Self> {
		let icon = match &config.icon {
			Some(file) => {
				let (path, width, height) = png(root, file)?;

				ensure!(
					width == height && width >= MIN_ICON,
					"icon は一辺 {MIN_ICON} 画素以上の正方形の PNG にしてください（{width} x {height}）"
				);
				Some(path)
			}
			None => None,
		};
		let splash = match &config.splash {
			Some(splash) => {
				let image = match &splash.image {
					Some(file) => Some(png(root, file)?.0),
					None => None,
				};
				let color = splash
					.background_color
					.clone()
					.unwrap_or_else(|| "#FFFFFF".to_owned());
				let valid = color.strip_prefix('#').is_some_and(|hex| {
					hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
				});

				ensure!(
					valid,
					"splash.backgroundColor は #RRGGBB の形で指定してください"
				);
				Some(Splash { image, color })
			}
			None => None,
		};

		Ok(Self { icon, splash })
	}
}

/// プロジェクト内の PNG だけを受け付け、実体の場所と大きさを返す。
fn png(root: &Path, file: &str) -> Result<(PathBuf, u32, u32)> {
	let path = root
		.join(file)
		.canonicalize()
		.with_context(|| format!("画像 {file} がありません"))?;

	ensure!(
		path.starts_with(root) && path.is_file(),
		"画像はプロジェクト内のファイルを指定してください: {file}"
	);
	ensure!(
		path.metadata()?.len() <= MAX_BYTES,
		"画像 {file} は 10 MiB 以下にしてください"
	);

	// 署名と、直後の IHDR にある幅と高さを読む。
	let mut header = [0; 24];

	fs::File::open(&path)?
		.read_exact(&mut header)
		.with_context(|| format!("画像 {file} が PNG ではありません"))?;
	ensure!(
		header.starts_with(b"\x89PNG\r\n\x1a\n") && &header[12..16] == b"IHDR",
		"画像 {file} が PNG ではありません"
	);

	let width = u32::from_be_bytes([header[16], header[17], header[18], header[19]]);
	let height = u32::from_be_bytes([header[20], header[21], header[22], header[23]]);

	Ok((path, width, height))
}
