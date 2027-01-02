//! 実行ファイルを起動し、更新を画像にするまでを通して確認する。

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ruvo_protocol::{Asset, Module, ServerMessage, Style, Update};

/// テストごとの作業場所を作る。
fn directory(name: &str) -> PathBuf {
	let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);

	std::fs::create_dir_all(&path).unwrap();
	path
}

/// 押すと青から赤になる、画面いっぱいのボタンの更新を作る。`click` は押したときに実行する。
fn update(click: &str) -> String {
	let code = format!(
		"const {{ commit, onEvent }} = globalThis.__ruvo;
		commit([['create',1,'button'],['root',1]]);
		onEvent((id, type) => {{ if (type === 'click') {{ {click} }} }});"
	);

	ServerMessage::Update(Update {
		allow_http: false,
		reset_state: false,
		full_assets: false,
		rev: 1,
		entry: "src/App.js".into(),
		modules: vec![Module {
			id: "src/App.js".into(),
			code,
			map: None,
		}],
		styles: vec![Style {
			id: "src/App.css".into(),
			css: "button { flex-grow: 1; border-radius: 0; background: #0000ff }
				button.on { background: #ff0000 }"
				.into(),
		}],
		assets: Vec::new(),
		removed: Vec::new(),
	})
	.to_json()
}

/// 更新を書き出し、20x10の画面で実行する。
fn run(directory: &Path, update: &str, arguments: &[&str]) -> Output {
	let file = directory.join("update.json");

	std::fs::write(&file, update).unwrap();
	Command::new(env!("CARGO_BIN_EXE_ruvo-shell-headless"))
		.arg(file)
		.args(arguments)
		.env("RUVO_HEADLESS_OUT", directory.join("out.png"))
		.env("RUVO_HEADLESS_SIZE", "20x10")
		.env("RUVO_HEADLESS_SCALE", "2")
		.output()
		.unwrap()
}

/// 保存された画像の大きさと、中央の画素を読む。
fn center(directory: &Path) -> ((u32, u32), [u8; 4]) {
	let file = std::fs::File::open(directory.join("out.png")).unwrap();
	let mut reader = png::Decoder::new(std::io::BufReader::new(file))
		.read_info()
		.unwrap();
	let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
	let info = reader.next_frame(&mut pixels).unwrap();
	let at = ((info.height / 2 * info.width + info.width / 2) * 4) as usize;

	(
		(info.width, info.height),
		pixels[at..at + 4].try_into().unwrap(),
	)
}

const RED: &str = "commit([['prop',1,'class','on']])";

/// 倍率を掛けた大きさで保存され、押した後の状態が描かれることを確認する。
#[test]
fn taps_change_the_picture() {
	let directory = directory("taps");
	let output = run(&directory, &update(RED), &[]);

	assert!(output.status.success(), "{output:?}");
	assert_eq!(center(&directory), ((40, 20), [0, 0, 255, 255]));
	let output = run(&directory, &update(RED), &["--tap", "10,5"]);

	assert!(output.status.success(), "{output:?}");
	assert_eq!(center(&directory), ((40, 20), [255, 0, 0, 255]));
}

/// アプリの例外と、間違った引数で失敗することを確認する。
#[test]
fn problems_fail_the_run() {
	let directory = directory("problems");
	let broken = update("throw new Error('だめ')");
	let output = run(&directory, &broken, &["--tap", "10,5"]);

	assert!(!output.status.success());
	assert!(String::from_utf8_lossy(&output.stdout).contains("だめ"));
	assert!(!run(&directory, &broken, &["--tap", "10"]).status.success());
	assert!(!run(&directory, "{}", &[]).status.success());
}

/// `import` したPNGが、透明な部分を保って描かれることを確認する。
#[test]
fn imported_images_are_drawn() {
	let directory = directory("assets");
	let mut data = Vec::new();
	let mut encoder = png::Encoder::new(&mut data, 1, 1);

	encoder.set_color(png::ColorType::Rgba);
	let mut writer = encoder.write_header().unwrap();

	writer.write_image_data(&[0, 255, 0, 128]).unwrap();
	writer.finish().unwrap();
	let update = ServerMessage::Update(Update {
		reset_state: false,
		rev: 1,
		entry: "src/App.js".into(),
		modules: vec![Module {
			id: "src/App.js".into(),
			code: "globalThis.__ruvo.commit([['create',1,'image'],
				['prop',1,'src','ruvo-asset:src/dot.png'],['root',1]]);"
				.into(),
			map: None,
		}],
		assets: vec![Asset {
			id: "src/dot.png".into(),
			data,
		}],
		..Update::default()
	});
	let output = run(&directory, &update.to_json(), &[]);

	assert!(output.status.success(), "{output:?}");
	let [red, green, blue, _] = center(&directory).1;

	assert!((126..=128).contains(&red) && green == 255 && red == blue);
}

/// ボタンの名前で操作し、期待したラベルがない場合は失敗する。
#[test]
fn press_and_expect_labels() {
	let folder = directory("labels");
	let change = r#"commit([['prop',1,'aria-label','押しました']]);"#;
	let labeled = update(change).replace("['root',1]", "['prop',1,'aria-label','試す'],['root',1]");
	let output = run(
		&folder,
		&labeled,
		&[
			"--expect",
			"試す",
			"--press",
			"試す",
			"--expect",
			"押しました",
		],
	);

	assert!(output.status.success(), "{output:?}");

	for args in [
		["--expect", "押しました"],
		["--press", "ない"],
		["--tap", "NaN,10"],
	] {
		assert!(!run(&folder, &labeled, &args).status.success());
	}
}

/// 写真の JPEG と PNG をデータ URL のまま読み、中央の画素の色まで確認する。
#[test]
fn inline_photos_are_drawn() {
	use base64::{Engine as _, engine::general_purpose::STANDARD};
	use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

	let directory = directory("inline");
	let photo = DynamicImage::ImageRgb8(RgbImage::from_pixel(2, 2, Rgb([0, 255, 0])));

	for (kind, format) in [("jpeg", ImageFormat::Jpeg), ("png", ImageFormat::Png)] {
		let mut file = std::io::Cursor::new(Vec::new());

		photo.write_to(&mut file, format).unwrap();

		let source = format!(
			"data:image/{kind};base64,{}",
			STANDARD.encode(file.into_inner())
		);
		let update = ServerMessage::Update(Update {
			rev: 1,
			entry: "src/App.js".into(),
			modules: vec![Module {
				id: "src/App.js".into(),
				code: format!(
					"globalThis.__ruvo.commit([['create',1,'image'],
					['prop',1,'src','{source}'],['root',1]]);"
				),
				map: None,
			}],
			..Update::default()
		});
		let output = run(&directory, &update.to_json(), &[]);

		assert!(output.status.success(), "{output:?}");
		let [red, green, blue, _] = center(&directory).1;

		assert!(
			red < 5 && green > 250 && blue < 5,
			"{kind}: {red}, {green}, {blue}"
		);
	}
}
