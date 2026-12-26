//! `import` した画像が、OS での読み込みを経て画面に描かれることを確認する。

#![cfg(feature = "development")]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use ruvo_platform::{LogLevel, RenderError};
use ruvo_protocol::{Asset, Module, ServerMessage, Update};
use ruvo_render_cpu::Frame;
use ruvo_shell_android::host::Host;
use ruvo_shell_android::services::{Image, Services, Surface};
use ruvo_shell_android::viewport::WindowMetrics;

/// `red` と `large` を、それぞれ違う解像度の赤い画像として読む OS。
#[derive(Default)]
struct FakeOs {
	logs: RefCell<Vec<String>>,
	decodes: Cell<usize>,
}

impl Services for FakeOs {
	/// 記録をためる。
	fn log(&self, _level: LogLevel, message: &str) {
		self.logs.borrow_mut().push(message.to_owned());
	}
	/// 使わない。
	fn read_clipboard(&self) -> Option<String> {
		None
	}
	/// 使わない。
	fn write_clipboard(&self, _text: &str) -> Result<(), ruvo_platform::DeviceError> {
		Err(ruvo_platform::DeviceError::Unavailable)
	}
	/// 決まった画像を返す。
	fn decode_image(&self, data: &[u8]) -> Option<Image> {
		self.decodes.set(self.decodes.get() + 1);

		if data == b"large" {
			return Some(Image {
				width: 512,
				height: 512,
				pixels: [255, 0, 0, 255].repeat(512 * 512),
				natural: ruvo_platform::Size {
					width: 2.0,
					height: 1.0,
				},
			});
		}

		(data == b"red").then(|| Image {
			width: 2,
			height: 1,
			pixels: [255, 0, 0, 255].repeat(2),
			natural: ruvo_platform::Size {
				width: 2.0,
				height: 1.0,
			},
		})
	}
}

/// 最後に表示した画素を覚える描画面。
struct FakeSurface(Rc<RefCell<Vec<u8>>>);

impl Surface for FakeSurface {
	/// 画素を写す。
	fn present(&mut self, frame: Frame<'_>) -> Result<(), RenderError> {
		*self.0.borrow_mut() = frame.pixels.to_vec();
		Ok(())
	}
}

/// 左上に `source` の画像を縦に並べ、左上の画素、記録と展開した回数を返す。
fn show(source: &str, data: &[u8], count: u32) -> ([u8; 4], Vec<String>, usize) {
	let metrics = WindowMetrics {
		width: 20.0,
		height: 20.0,
		density: 1.0,
		bars: [0.0; 4],
		ime_bottom: 0.0,
		dark: false,
		reduced_motion: false,
		font_scale: 1.0,
		high_contrast: false,
		fold: None,
	};
	let os = Rc::new(FakeOs::default());
	let mut host = Host::new(os.clone(), None, &metrics, "ja-JP", || {}).unwrap();
	let pixels = Rc::default();

	host.set_surface(Some(Box::new(FakeSurface(Rc::clone(&pixels)))));
	let code = format!(
		"const commands = [['create',1,'view']];
		for (let id = 2; id < {count} + 2; id++) {{
			commands.push(['create',id,'image'],['prop',id,'src','{source}'],['insert',1,id,null]);
		}}
		commands.push(['root',1]);
		globalThis.__ruvo.commit(commands);"
	);
	let update = ServerMessage::Update(Update {
		reset_state: false,
		rev: 1,
		entry: "src/App.tsx".into(),
		modules: vec![Module {
			id: "src/App.tsx".into(),
			code,
			map: None,
		}],
		assets: vec![Asset {
			id: "src/logo.png".into(),
			data: data.to_vec(),
		}],
		..Update::default()
	});

	host.receive(&update.to_json());
	assert!(host.take_output().frame);
	host.draw();
	let pixel = pixels.borrow()[..4].try_into().unwrap();

	(pixel, os.logs.take(), os.decodes.get())
}

/// 読み込んだ画像の画素が、そのまま画面に出る。
#[test]
fn shows_imported_images() {
	let (pixel, logs, _) = show("ruvo-asset:src/logo.png", b"red", 1);

	assert_eq!(pixel, [255, 0, 0, 255], "{logs:?}");
}

/// OS が読めない画像は、ファイル名の分かる記録になる。
#[test]
fn reports_unreadable_images() {
	let (pixel, logs, decodes) = show("ruvo-asset:src/logo.png", b"broken", 3);

	assert_eq!(decodes, 1);
	assert_ne!(pixel, [255, 0, 0, 255]);
	assert!(
		logs.iter().any(|log| log.contains("src/logo.png")),
		"{logs:?}"
	);
}

/// 同じ画像を 100 行で使っても、OS に頼む展開は 1 回だけ。
#[test]
fn decodes_repeated_rows_once() {
	let (pixel, logs, decodes) = show("ruvo-asset:src/logo.png", b"large", 100);

	assert_eq!(pixel, [255, 0, 0, 255], "{logs:?}");
	assert_eq!(decodes, 1);
}
