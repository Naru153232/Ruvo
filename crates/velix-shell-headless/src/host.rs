//! ウィンドウのないホスト。Engineの依頼を覚えておき、呼び出し元が後で処理する。

use std::cell::RefCell;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use velix_platform::{Event, ImageId, LogLevel, Platform, Size, Time};
use velix_protocol::EngineMessage;

/// Engineの依頼と、その処理に使う値。
#[derive(Default)]
pub struct Requests {
	pub frame: bool,
	pub wake: Option<Time>,
	pub messages: Vec<EngineMessage>,
	/// 読み込みが済んだ画像と、解放してよい画像。
	pub images: Vec<(ImageId, Result<Pixels, String>)>,
	pub released: Vec<ImageId>,
	/// 実際の時計の代わりに使う時刻。
	pub fixed_time: Option<Time>,
}

/// アルファを乗算済みのRGBA8の画像。
pub struct Pixels {
	pub width: u16,
	pub height: u16,
	pub data: Vec<u8>,
}

/// Engineに渡すホスト。
pub struct HeadlessPlatform {
	start: Instant,
	requests: Rc<RefCell<Requests>>,
}

impl HeadlessPlatform {
	/// 依頼を書き込む場所を受け取って作る。
	pub fn new(requests: Rc<RefCell<Requests>>) -> Self {
		Self {
			start: Instant::now(),
			requests,
		}
	}
}

impl Platform for HeadlessPlatform {
	/// 開発サーバーに伝える名前を返す。
	fn name(&self) -> &str {
		"headless"
	}

	/// 決められた時刻か、起動からの時間を返す。
	fn now(&self) -> Time {
		let fixed = self.requests.borrow().fixed_time;
		fixed.unwrap_or_else(|| self.start.elapsed().as_secs_f64() * 1000.0)
	}

	/// 描画の依頼を覚える。
	fn request_frame(&mut self) {
		self.requests.borrow_mut().frame = true;
	}

	/// 起こす時刻を覚える。
	fn wake_at(&mut self, time: Option<Time>) {
		self.requests.borrow_mut().wake = time;
	}

	/// 返事をためる。
	fn send(&mut self, message: EngineMessage) {
		self.requests.borrow_mut().messages.push(message);
	}

	/// 記録を標準エラー出力に出す。
	fn log(&mut self, level: LogLevel, message: &str) {
		let level = match level {
			LogLevel::Debug => "debug",
			LogLevel::Info => "info",
			LogLevel::Warn => "warn",
			LogLevel::Error => "error",
		};
		eprintln!("[{level}] {message}");
	}

	/// PNGのファイルを読む。結果は次に処理が回ったときに渡す。
	fn load_image(&mut self, id: ImageId, source: &str) {
		let result = read_png(Path::new(source));
		self.requests.borrow_mut().images.push((id, result));
	}

	/// 解放する画像を覚える。
	fn release_image(&mut self, id: ImageId) {
		self.requests.borrow_mut().released.push(id);
	}
}

impl Pixels {
	/// 画像の大きさを返す。
	pub fn size(&self) -> Size {
		Size {
			width: self.width.into(),
			height: self.height.into(),
		}
	}

	/// 読み込んだ結果を知らせるイベントを作る。
	pub fn loaded(id: ImageId, result: Result<Size, String>) -> Event {
		Event::ImageLoaded { id, result }
	}
}

/// PNGを、アルファを乗算済みのRGBA8として読む。
fn read_png(path: &Path) -> Result<Pixels, String> {
	let file = File::open(path).map_err(|error| error.to_string())?;
	let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
	decoder.set_transformations(
		png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
	);
	let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
	let size = reader.output_buffer_size().ok_or("画像が大きすぎます")?;
	let mut buffer = vec![0; size];
	let info = reader
		.next_frame(&mut buffer)
		.map_err(|error| error.to_string())?;
	buffer.truncate(info.buffer_size());
	let premultiply =
		|value: u8, alpha: u8| ((u16::from(value) * u16::from(alpha) + 127) / 255) as u8;
	let data = match info.color_type {
		png::ColorType::Rgba => buffer
			.chunks_exact(4)
			.flat_map(|p| {
				[
					premultiply(p[0], p[3]),
					premultiply(p[1], p[3]),
					premultiply(p[2], p[3]),
					p[3],
				]
			})
			.collect(),
		png::ColorType::GrayscaleAlpha => buffer
			.chunks_exact(2)
			.flat_map(|p| {
				let gray = premultiply(p[0], p[1]);
				[gray, gray, gray, p[1]]
			})
			.collect(),
		other => return Err(format!("未対応の色の形式です: {other:?}")),
	};
	let side = |length: u32| u16::try_from(length).map_err(|_| "画像が大きすぎます".to_owned());
	Ok(Pixels {
		width: side(info.width)?,
		height: side(info.height)?,
		data,
	})
}

/// 不透明な画面をPNGで保存する。読む側が途中の内容を見ないように、書き終えてから置き換える。
pub fn write_png(path: &PathBuf, width: u32, height: u32, pixels: &[u8]) -> std::io::Result<()> {
	let partial = path.with_extension("png.part");
	let file = BufWriter::new(File::create(&partial)?);
	let mut encoder = png::Encoder::new(file, width, height);
	encoder.set_color(png::ColorType::Rgba);
	encoder.set_depth(png::BitDepth::Eight);
	let mut writer = encoder.write_header()?;
	writer.write_image_data(pixels)?;
	writer.finish()?;
	std::fs::rename(partial, path)
}
