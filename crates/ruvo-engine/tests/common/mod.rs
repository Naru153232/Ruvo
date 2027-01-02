//! 本物のJSエンジンと、幅の決まった文字を使って、Engineを画面なしで動かす。

#![allow(dead_code, reason = "テストごとに使う部分が違う")]

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use ruvo_engine::Engine;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::*;
use ruvo_protocol::{Asset, EngineMessage, Module, Style, Update};

/// Engineがホストに頼んだこと。
#[derive(Default)]
pub struct Record {
	pub now: Time,
	pub frame_requested: bool,
	pub wake: Option<Time>,
	pub sent: Vec<EngineMessage>,
	pub logs: Vec<String>,
	pub text_input: Option<TextInput>,
	/// アプリが編集中の文字を変えたと知らされた回数。
	pub text_input_changes: usize,
	pub clipboard: String,
	pub copies: usize,
	pub impacts: Vec<Impact>,
	pub deny_copy: bool,
	pub locations: Vec<u64>,
	pub cancelled_locations: Vec<u64>,
	pub captures: Vec<u64>,
	pub cancelled_captures: Vec<u64>,
	pub notifications: Vec<NotificationRequest>,
	pub cancelled_notifications: Vec<u64>,
	/// 後から結果を返す依頼の番号と、中止された番号。中身は残さない。
	pub services: Vec<u64>,
	/// `fetch` の依頼。秘密の値を含まない架空の内容だけを使う。
	pub fetches: Vec<ruvo_platform::HttpRequest>,
	/// 実際に通信せず画像の取得を受け付ける。
	pub network: bool,
	/// 通信中のスレッドが止まらず、必ず完了を通知するホストを模擬する。
	pub waits_for_download: bool,
	pub cancelled_services: Vec<u64>,
	/// 画像として渡された番号とバイト列。
	pub images: Vec<(ImageId, Vec<u8>)>,
	pub released_images: Vec<ImageId>,
	/// 同期の SVG 展開を使う試験だけ、読み取った回数を数える。
	pub svg_reads: Option<usize>,
	/// 端より先へ引けるホストとして動くか。
	pub bounces: bool,
	/// スクロール中にホストと同じバーを重ねる。
	pub bars: bool,
	/// OS のガラスを表示できるホストとして動くか。
	pub glass: bool,
	/// 移動する画面を手前の面に分けるか。
	pub separates: bool,
	/// 最後に渡された、重ねる表示。
	pub overlays: Vec<Overlay>,
	/// 重ねる表示が渡された回数。
	pub overlay_updates: usize,
}

/// 頼まれたことを記録するだけのホスト。
pub struct TestPlatform(
	pub Rc<RefCell<Record>>,
	pub Option<ruvo_storage::FileStorage>,
);

impl Platform for TestPlatform {
	/// 保存のテストだけが専用ディレクトリを割り当てる。
	fn storage(&mut self) -> Option<&mut dyn StorageBackend> {
		Some(self.1.as_mut()?)
	}
	/// 名前を返す。
	fn name(&self) -> &str {
		"test"
	}
	/// 端より先へ引けるかは、テストが決める。
	fn scroll_style(&self) -> ScrollStyle {
		ScrollStyle {
			overscroll: match self.0.borrow().bounces {
				true => OverscrollStyle::Bounce,
				false => OverscrollStyle::None,
			},
			bars: self.0.borrow().bars,
		}
	}
	/// テストが決めた時刻を返す。
	fn now(&self) -> Time {
		self.0.borrow().now
	}
	/// 描画の依頼を記録する。
	fn request_frame(&mut self) {
		self.0.borrow_mut().frame_requested = true;
	}
	/// 時刻の依頼を記録する。
	fn wake_at(&mut self, time: Option<Time>) {
		self.0.borrow_mut().wake = time;
	}
	/// 開発サーバーへの返事を記録する。
	fn send(&mut self, message: EngineMessage) {
		self.0.borrow_mut().sent.push(message);
	}
	/// 記録をためる。
	fn log(&mut self, _: LogLevel, message: &str) {
		self.0.borrow_mut().logs.push(message.to_owned());
	}
	/// 入力欄の状態を記録する。
	fn set_text_input(&mut self, input: Option<TextInput>) {
		self.0.borrow_mut().text_input = input;
	}
	/// 画像のバイト列を記録する。
	fn load_image_data(&mut self, id: ImageId, data: &[u8]) -> bool {
		self.0.borrow_mut().images.push((id, data.to_vec()));
		data != b"unsupported"
	}
	/// 試験で有効にした場合だけ画像の大きさを返し、通常の画像読み込みを省く。
	fn read_svg(&mut self, _: &[u8]) -> Option<Result<VectorImage, String>> {
		let mut record = self.0.borrow_mut();

		*record.svg_reads.as_mut()? += 1;
		Some(Ok(VectorImage {
			size: Size {
				width: 32.0,
				height: 32.0,
			},
			commands: Vec::new(),
			unsupported: Vec::new(),
		}))
	}
	/// 解放された画像を記録する。
	fn release_image(&mut self, id: ImageId) {
		self.0.borrow_mut().released_images.push(id);
	}
	/// 編集中の文字が変わった知らせを数える。
	fn text_input_changed(&mut self) {
		self.0.borrow_mut().text_input_changes += 1;
	}
	/// OS のガラスを表示できるかは、テストが決める。
	fn supports_glass(&self) -> bool {
		self.0.borrow().glass
	}
	/// 移動する画面を分けるかは、テストが決める。
	fn separates_moving(&self) -> bool {
		self.0.borrow().separates
	}
	/// 重ねる表示を記録する。
	fn set_overlays(&mut self, overlays: &[Overlay]) {
		let mut record = self.0.borrow_mut();

		record.overlays = overlays.to_vec();
		record.overlay_updates += 1;
	}
	/// 架空の座標を返すテスト用ホスト。
	fn supports_location(&self) -> bool {
		true
	}
	/// 初期状態は利用者がまだ選んでいない設定にする。
	fn location_permission(&self) -> Result<LocationPermission, DeviceError> {
		Ok(LocationPermission::Prompt)
	}
	/// 処理は試験側で明示的に完了させる。
	fn start_location(&mut self, token: u64) -> Result<(), DeviceError> {
		self.0.borrow_mut().locations.push(token);
		Ok(())
	}
	/// 中止された番号を後から確かめる。
	fn cancel_location(&mut self, token: u64) {
		self.0.borrow_mut().cancelled_locations.push(token);
	}
	/// テスト時の合成画像だけを受け付ける。
	fn supports_camera(&self) -> bool {
		true
	}
	/// 利用者が選択するまで完了を保留する。
	fn start_capture(&mut self, token: u64) -> Result<(), DeviceError> {
		self.0.borrow_mut().captures.push(token);
		Ok(())
	}
	/// 中止された撮影を記録する。
	fn cancel_capture(&mut self, token: u64) {
		self.0.borrow_mut().cancelled_captures.push(token);
	}
	/// 描画先が読み出した画素だけを記録する。
	fn load_camera_image(&mut self, id: ImageId, frame: &CameraFrame) {
		self.0
			.borrow_mut()
			.images
			.push((id, frame.pixels().to_vec()));
	}
	/// 実際の OS に通知を送らず、依頼と中止の番号を記録する。
	fn supports_notifications(&self) -> bool {
		true
	}
	/// 完了のタイミングは各テストで決定する。
	fn start_notification(&mut self, request: NotificationRequest) -> Result<(), DeviceError> {
		self.0.borrow_mut().notifications.push(request);
		Ok(())
	}
	/// OS に中止を伝えたことを記録する。
	fn cancel_notification(&mut self, token: u64) {
		self.0.borrow_mut().cancelled_notifications.push(token);
	}
	/// 値の保管と、明示された場合だけ通信を模擬する。
	fn service_support(&self) -> ServiceSupport {
		ServiceSupport {
			secrets: true,
			network: self.0.borrow().network,
			native: &["photos"],
			..ServiceSupport::default()
		}
	}
	/// 完了は試験側が決める。`fetch` のほかの依頼の中身は、受け取った時点で捨てる。
	fn start_service(&mut self, token: u64, request: ServiceRequest) -> Result<(), DeviceError> {
		let mut record = self.0.borrow_mut();

		record.services.push(token);

		if let ServiceRequest::Http(request) = request
			&& request.raw
		{
			record.fetches.push(request);
		}

		Ok(())
	}
	/// 中止された番号を後から確かめる。
	fn cancel_service(&mut self, token: u64) {
		self.0.borrow_mut().cancelled_services.push(token);
	}
	/// 画像を取得している最中に中止できるかはテストで決める。
	fn cancel_image_download(&mut self, token: u64) -> bool {
		if self.0.borrow().waits_for_download {
			return false;
		}

		self.cancel_service(token);
		true
	}
	/// クリップボードを読む。
	fn read_clipboard(&mut self) -> Option<String> {
		Some(self.0.borrow().clipboard.clone())
	}
	/// 端末に触れず、2 種類の操作だけを記録する。
	fn device_support(&self) -> DeviceSupport {
		DeviceSupport {
			clipboard_write: true,
			haptics: true,
		}
	}
	/// 許可された場合だけ文字列を保存する。
	fn copy_text(&mut self, text: &str) -> Result<(), DeviceError> {
		let mut record = self.0.borrow_mut();

		if record.deny_copy {
			return Err(DeviceError::Denied);
		}

		record.copies += 1;
		text.clone_into(&mut record.clipboard);
		Ok(())
	}
	/// フィードバックの種類と順序だけを記録する。
	fn impact(&mut self, style: Impact) -> Result<(), DeviceError> {
		self.0.borrow_mut().impacts.push(style);
		Ok(())
	}
}

/// どの文字も幅が10で、1行の高さが20のフォント。
pub struct TestText;

/// 行に分けた文字。
struct Lines {
	/// 各行のバイトの範囲。
	lines: Vec<Range<usize>>,
	text: String,
	/// 書式ごとの、文字の終わる位置と書式。
	styles: Vec<(usize, TextStyle)>,
}

const ADVANCE: f32 = 10.0;
const LINE: f32 = 20.0;

impl TextSystem for TestText {
	/// 空白の位置で折り返す。
	fn layout(&mut self, paragraph: &Paragraph, max_width: Option<f32>) -> Rc<dyn TextLayout> {
		let text: String = paragraph.spans.iter().map(|span| &*span.text).collect();
		let max = max_width
			.filter(|_| paragraph.wrap)
			.map_or(usize::MAX, |width| (width / ADVANCE) as usize);
		let mut lines = vec![Range::default()];

		for word in text.split_inclusive([' ', '\n']) {
			let line = lines.last_mut().expect("必ず1行ある");
			let used = text[line.clone()].chars().count();
			let broken = text[line.clone()].ends_with('\n');

			if broken || used > 0 && used + word.trim_end().chars().count() > max {
				let start = line.end;

				lines.push(start..start + word.len());
			} else {
				line.end += word.len();
			}
		}

		if text.ends_with('\n') {
			lines.push(text.len()..text.len());
		}

		lines.truncate(
			paragraph
				.max_lines
				.map_or(usize::MAX, |lines| lines as usize),
		);

		let mut end = 0;
		let styles = paragraph.spans.iter().map(|span| {
			end += span.text.len();
			(end, span.style.clone())
		});

		Rc::new(Lines {
			lines,
			styles: styles.collect(),
			text,
		})
	}
	/// フォントは増やせない。
	fn register_font(&mut self, _: Vec<u8>) -> Result<Vec<String>, String> {
		Err("使えません".into())
	}
}

impl TextLayout for Lines {
	/// 一番長い行の幅と、行数分の高さを返す。
	fn size(&self) -> Size {
		let width = |line: &Range<usize>| self.text[line.clone()].trim_end().chars().count();

		Size {
			width: self.lines.iter().map(width).max().unwrap_or(0) as f32 * ADVANCE,
			height: self.lines.len() as f32 * LINE,
		}
	}
	/// 1行目の基線を返す。
	fn baseline(&self) -> f32 {
		15.0
	}
	/// 行ごとに文字列のまま描く。
	fn draw(&self, origin: Point, commands: &mut Vec<Command>) {
		for (index, line) in self.lines.iter().enumerate() {
			let mut start = line.start;

			for (end, style) in &self.styles {
				let end = (*end).min(line.end);

				if start >= end || self.text[start..end].trim().is_empty() {
					start = start.max(end);
					continue;
				}

				let before = self.text[line.start..start].chars().count();

				commands.push(Command::Text(TextRun {
					text: self.text[start..end].trim_end().to_owned(),
					style: style.clone(),
					origin: Point {
						x: origin.x + before as f32 * ADVANCE,
						y: origin.y + index as f32 * LINE,
					},
				}));
				start = end;
			}
		}
	}
	/// 行の中の文字数から位置を求める。
	fn caret(&self, offset: usize) -> Rect {
		self.caret_at(TextPosition {
			offset,
			line_end: false,
		})
	}
	/// 折り返しの位置では、指定した側の行に置く。
	fn caret_at(&self, position: TextPosition) -> Rect {
		let TextPosition { offset, line_end } = position;
		let before = |line: &Range<usize>| line.start < offset || !line_end && line.start == offset;
		let row = self.lines.iter().rposition(before).unwrap_or(0);
		let column = self.text[self.lines[row].start..offset].chars().count();

		Rect::new(column as f32 * ADVANCE, row as f32 * LINE, 0.0, LINE)
	}
	/// 一番近い境界を返す。
	fn offset_at(&self, point: Point) -> usize {
		self.position_at(point).offset
	}
	/// 点のある行の中で、一番近い境界を返す。
	fn position_at(&self, point: Point) -> TextPosition {
		let last = self.lines.len() - 1;
		let row = ((point.y / LINE).max(0.0) as usize).min(last);
		let line = self.lines[row].clone();
		let text = self.text[line.clone()].trim_end_matches('\n');
		let count = (point.x / ADVANCE).round().max(0.0) as usize;
		let mut offsets = text.char_indices().map(|(index, _)| index);
		let offset = line.start + offsets.nth(count).unwrap_or(text.len());

		TextPosition {
			offset,
			line_end: row < last && offset == line.end,
		}
	}
	/// 範囲を行ごとの矩形で返す。
	fn selection(&self, range: Range<usize>) -> Vec<Rect> {
		let columns = |text: &str| text.chars().count() as f32 * ADVANCE;
		let mut areas = Vec::new();

		for (row, line) in self.lines.iter().enumerate() {
			let (start, end) = (range.start.max(line.start), range.end.min(line.end));

			if start < end {
				let x = columns(&self.text[line.start..start]);
				let width = columns(&self.text[start..end]);

				areas.push(Rect::new(x, row as f32 * LINE, width, LINE));
			}
		}

		areas
	}
}

/// 動いているアプリ。
pub struct App<J = QuickJsEngine> {
	pub engine: Engine<TestPlatform, J, TestText>,
	pub record: Rc<RefCell<Record>>,
	rev: u64,
}

/// 更新に入れるモジュールを作る。
pub fn module(id: &str, code: &str) -> Module {
	Module {
		id: id.into(),
		code: code.into(),
		map: None,
	}
}

impl App {
	/// 幅400、高さ300の空の画面を作る。
	pub fn new() -> Self {
		Self::from_js(QuickJsEngine::new().unwrap())
	}

	/// 要素を作る命令とCSSから画面を作る。命令は `commit` に渡す配列の中身。
	pub fn with_ops(ops: &str, css: &str) -> Self {
		let mut app = Self::new();
		let code = format!("globalThis.__ruvo.commit([{ops}]);");

		app.update(vec![module("src/App.tsx", &code)], css);
		assert_eq!(app.errors(), Vec::<String>::new());
		app
	}
}

impl<J: JsEngine> App<J> {
	/// 同じ検証を各 OS の JavaScript 実装でも行えるようにする。
	pub fn from_js(js: J) -> Self {
		Self::with_storage(js, None)
	}

	/// 指定されたストレージを使う。テストの実行環境のユーザー設定には触れない。
	pub fn with_storage(js: J, storage: Option<ruvo_storage::FileStorage>) -> Self {
		Self::with_record(js, storage, Record::default())
	}

	/// ホストの能力は起動時に伝わるので、`record` で先に決めておく。
	pub fn with_record(js: J, storage: Option<ruvo_storage::FileStorage>, record: Record) -> Self {
		let record = Rc::new(RefCell::new(record));
		let engine = Engine::new(
			TestPlatform(record.clone(), storage),
			js,
			TestText,
			Viewport::new(400.0, 300.0, 1.0),
		);

		Self {
			engine: engine.unwrap(),
			record,
			rev: 0,
		}
	}

	/// 更新を送って描く。
	pub fn update(&mut self, modules: Vec<Module>, css: &str) {
		self.rev += 1;
		let styles = match css.is_empty() {
			true => Vec::new(),
			false => vec![Style {
				id: "src/App.css".into(),
				css: css.into(),
			}],
		};

		self.engine.apply_update(Update {
			allow_http: false,
			reset_state: false,
			full_assets: false,
			rev: self.rev,
			entry: "src/App.tsx".into(),
			modules,
			styles,
			assets: Vec::new(),
			removed: Vec::new(),
		});
		self.engine.frame();
	}

	/// アセットだけの更新を送って描く。
	pub fn update_asset(&mut self, id: &str, data: &[u8]) {
		self.rev += 1;
		self.engine.apply_update(Update {
			reset_state: false,
			rev: self.rev,
			entry: "src/App.tsx".into(),
			assets: vec![Asset {
				id: id.into(),
				data: data.to_vec(),
			}],
			..Update::default()
		});
		self.engine.frame();
	}

	/// 開発サーバーへ送ったエラーを、`ファイル:行: 説明` の形で返す。
	pub fn errors(&self) -> Vec<String> {
		let record = self.record.borrow();
		let errors = record.sent.iter().filter_map(|message| match message {
			EngineMessage::Error(error) => Some(format!(
				"{}:{}: {}",
				error.module.as_deref().unwrap_or("?"),
				error.line.unwrap_or(0),
				error.message
			)),
			_ => None,
		});

		errors.collect()
	}

	/// 時刻を進め、頼まれていれば知らせてから描く。
	pub fn advance(&mut self, ms: Time) {
		self.record.borrow_mut().now += ms;
		let now = self.record.borrow().now;

		if self.record.borrow().wake.is_some_and(|wake| wake <= now) {
			// wake_at は一度だけ。次回分は Engine が必要な場合に改めて登録する。
			self.record.borrow_mut().wake = None;
			self.engine.handle(Event::Wake);
		}

		self.engine.frame();
	}

	/// ポインターのイベントを送る。
	pub fn pointer(&mut self, kind: PointerKind, phase: PointerPhase, x: f32, y: f32) -> bool {
		self.engine.handle(Event::Pointer(PointerEvent {
			id: 1,
			kind,
			phase,
			x,
			y,
			button: PointerButton::Primary,
			modifiers: Modifiers::default(),
			pen: Default::default(),
		}))
	}

	/// マウスで押して離す。
	pub fn click(&mut self, x: f32, y: f32) {
		self.pointer(PointerKind::Mouse, PointerPhase::Down, x, y);
		self.pointer(PointerKind::Mouse, PointerPhase::Up, x, y);
		self.engine.frame();
	}

	/// キーを押す。
	pub fn key(&mut self, key: &str) -> bool {
		self.engine.handle(Event::Key(KeyEvent {
			down: true,
			key: key.into(),
			code: key.into(),
			repeat: false,
			modifiers: Modifiers::default(),
		}))
	}

	/// 画面にある文字列を、描く順に返す。
	pub fn texts(&mut self) -> Vec<String> {
		let scene = self.engine.frame();
		let texts = scene.commands.iter().filter_map(|command| match command {
			Command::Text(run) => Some(run.text.clone()),
			_ => None,
		});

		texts.collect()
	}

	/// 塗った四角形の位置と大きさを、描く順に返す。
	pub fn boxes(&mut self) -> Vec<[f32; 4]> {
		let scene = self.engine.frame();
		let fills = scene.commands.iter().filter_map(|command| match command {
			Command::Fill { shape, .. } => {
				let rect = shape.rect;

				Some([rect.x, rect.y, rect.width, rect.height])
			}
			_ => None,
		});

		fills.collect()
	}
}
