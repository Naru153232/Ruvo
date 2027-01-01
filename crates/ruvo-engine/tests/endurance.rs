//! 1万回の反復更新で、画面の結果が正しく、メモリが増え続けないことを確かめる。
//!
//! 通常の `cargo test` では実行しない。実行方法:
//! `cargo test --release -p ruvo-engine --test endurance -- --ignored --nocapture --test-threads=1`
//! 回数は `RUVO_ENDURANCE_COUNT` で変えられる。

mod common;
#[path = "../../../benchmarks/rss.rs"]
mod rss;

use common::App;
use ruvo_compiler::Compiler;
use ruvo_platform::{Event, Viewport};
use ruvo_protocol::Update;
use std::alloc::{GlobalAlloc, Layout, System};
use std::fs;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// Rust 側で確保中のバイト数。QuickJS の C の確保は含まないので RSS も併せて見る。
static LIVE: AtomicUsize = AtomicUsize::new(0);

/// メモリの集計はプロセス全体の値なので、試験を一つずつ実行する。
static SERIAL: Mutex<()> = Mutex::new(());

/// システムの確保器を使いながら、確保中の量だけを数える。
struct Counting;

// SAFETY: 確保と解放はすべて `System` に任せ、受け取った Layout を変えない。
// 追加する処理はアトミックな加減算だけなので、どのスレッドから呼んでもよい。
unsafe impl GlobalAlloc for Counting {
	/// 確保に成功した量を足す。
	unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
		// SAFETY: 呼び出し元が守る条件をそのまま `System` に渡す。
		let pointer = unsafe { System.alloc(layout) };

		if !pointer.is_null() {
			LIVE.fetch_add(layout.size(), Ordering::Relaxed);
		}

		pointer
	}
	/// 解放した量を引く。
	unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
		// SAFETY: `pointer` はこの確保器、つまり `System` が同じ Layout で返したもの。
		unsafe { System.dealloc(pointer, layout) };
		LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
	}
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const ENTRY: &str = "src/App.tsx";
const STYLE: &str = "src/App.css";
/// 準備の後に許す Rust 側の増加。容量の倍増が一度起きても越えない大きさ。
const RUST_LIMIT: usize = 512 * 1024;
/// 準備の後に許す RSS の増加。確保器の保持分の揺れを含む。
const RSS_LIMIT_KIB: u64 = 16 * 1024;

/// 反復回数。指定がなければ1万回。
fn count() -> usize {
	std::env::var("RUVO_ENDURANCE_COUNT")
		.ok()
		.and_then(|text| text.parse().ok())
		.unwrap_or(10_000)
}

/// ある時点の集計。
#[derive(Clone, Copy)]
struct Sample {
	at: usize,
	rust: usize,
	rss_kib: Option<u64>,
}

/// 回収できるものを回収してから測る。
fn sample(app: &mut App, at: usize) -> Sample {
	app.engine.handle(Event::MemoryWarning);
	app.engine.frame();
	forget_host_records(app);
	Sample {
		at,
		rust: LIVE.load(Ordering::Relaxed),
		rss_kib: rss::rss_kib(),
	}
}

/// テスト用ホストの記録が増える分は、製品のメモリではないので毎回捨てる。
fn forget_host_records(app: &mut App) {
	let errors = app.errors();

	assert!(errors.is_empty(), "{errors:?}");
	let mut record = app.record.borrow_mut();

	record.sent = Vec::new();
	record.logs = Vec::new();
}

/// `step` を指定回数実行し、10分の1を準備とみなして、その後の増加を調べる。
fn measure(name: &str, app: &mut App, mut step: impl FnMut(&mut App, usize)) {
	let total = count();
	let every = (total / 10).max(1);
	let mut samples = Vec::with_capacity(16);
	let start = Instant::now();

	for index in 1..=total {
		step(app, index);
		forget_host_records(app);

		if index % every == 0 {
			samples.push(sample(app, index));
		}
	}

	let elapsed = start.elapsed();

	println!(
		"[{name}] {total} 回、{:.1} 秒、1回 {:.3} ms",
		elapsed.as_secs_f64(),
		elapsed.as_secs_f64() * 1000.0 / total as f64
	);

	for sample in &samples {
		println!(
			"[{name}] {:>7} 回後: Rust {:>10} B、RSS {}",
			sample.at,
			sample.rust,
			sample
				.rss_kib
				.map_or_else(|| "欠測".to_owned(), |kib| format!("{kib} KiB"))
		);
	}

	let (first, last) = (samples[0], samples[samples.len() - 1]);
	let rust = last.rust.saturating_sub(first.rust);

	assert!(
		rust <= RUST_LIMIT,
		"{name}: Rust 側が {rust} バイト増えました"
	);

	if let (Some(before), Some(after)) = (first.rss_kib, last.rss_kib) {
		let grown = after.saturating_sub(before);

		assert!(
			grown <= RSS_LIMIT_KIB,
			"{name}: RSS が {grown} KiB 増えました"
		);
	}
}

/// 実際の SDK とコンパイラで、`source` と `css` の更新を作る。
fn compile(source: &str, css: &str) -> Update {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();

	fs::create_dir(root.join("src")).unwrap();
	fs::write(root.join(ENTRY), source).unwrap();
	fs::write(root.join(STYLE), css).unwrap();
	let mut compiler = Compiler::new(root, ENTRY);

	compiler.build_all().unwrap().into_update(1)
}

/// ソースを読み込んだアプリを作る。
fn start(source: &str, css: &str) -> App {
	let mut app = App::new();

	app.engine.apply_update(compile(source, css));
	app.engine.frame();
	forget_host_records(&mut app);
	app
}

/// `label` を持つ要素を、支援技術と同じ経路で一度押す。
fn press(app: &mut App, label: &str) {
	let nodes = app.engine.semantics();
	let node = nodes
		.iter()
		.find(|node| node.label == label)
		.unwrap_or_else(|| panic!("{label} がありません"));
	let id = node.id;

	assert!(
		app.engine.accessibility_activate(id),
		"{label} を押せません"
	);
	app.engine.frame();
}

const COUNTER: &str = r#"
	import { Button, Text, View, state } from "ruvo";
	import "./App.css";
	const count = state(0);
	export default function App() {
		return <View className="page">
			<Text>{"値 " + count.value}</Text>
			<Button onPress={() => count.value++}>増やす</Button>
		</View>;
	}
"#;
const COUNTER_CSS: &str = ".page{padding:8px;gap:4px}";

/// 一つの状態を1万回変え、最後の値が回数と一致する。
#[test]
#[ignore = "長時間試験"]
fn state_updates() {
	let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
	let mut app = start(COUNTER, COUNTER_CSS);

	measure("state", &mut app, |app, _| press(app, "増やす"));
	assert_eq!(app.texts()[0], format!("値 {}", count()));
}

/// 100行の一覧を出し入れし、ノード、リスナー、購読が残り続けないことを調べる。
#[test]
#[ignore = "長時間試験"]
fn node_churn() {
	let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
	let source = r#"
		import { Button, Text, View, state, computed } from "ruvo";
		import "./App.css";
		const round = state(0);
		function Row({ index }: { index: number }) {
			const local = state(index);
			const label = computed(() => round.value + ":" + local.value);
			return <View className="row">
				<Text>{label.value}</Text>
				<Button onPress={() => local.value++}>{"行" + index}</Button>
			</View>;
		}
		export default function App() {
			return <View>
				<Button onPress={() => round.value++}>切替</Button>
				{round.value % 2
					? Array.from({ length: 100 }, (_, i) => <Row key={round.value * 1000 + i} index={i} />)
					: null}
			</View>;
		}
	"#;
	let mut app = start(source, ".row{flex-direction:row;gap:4px}");

	measure("churn", &mut app, |app, index| {
		press(app, "切替");
		let rows = app.engine.semantics().len();

		assert_eq!(rows > 100, index % 2 == 1, "{index} 回目の要素数 {rows}");
	});
}

/// タイマー、購読、副作用を持つモジュールを1万回差し替え、状態が保たれる。
#[test]
#[ignore = "長時間試験"]
fn hot_reloads() {
	let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
	let source = COUNTER.replace(
		"const count = state(0);",
		r#"const count = state(0);
		import { effect, onAppEvent } from "ruvo";
		effect(() => console.log(count.value));
		onAppEvent("pause", () => count.value++);
		setInterval(() => {}, 1000);"#,
	);
	let versions = [
		compile(&source, COUNTER_CSS),
		compile(&source.replace("値 ", "数 "), COUNTER_CSS),
	];
	let mut app = start(&source, COUNTER_CSS);

	press(&mut app, "増やす");
	measure("reload", &mut app, |app, index| {
		let mut update = versions[index % 2].clone();

		update.rev = index as u64 + 1;
		app.engine.apply_update(update);
		let expected = ["値 1", "数 1"][index % 2];

		assert_eq!(app.texts()[0], expected, "{index} 回目");
	});
}

/// CSS だけを1万回差し替え、状態と画面が保たれる。
#[test]
#[ignore = "長時間試験"]
fn style_reloads() {
	let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
	let mut app = start(COUNTER, COUNTER_CSS);

	press(&mut app, "増やす");
	measure("css", &mut app, |app, index| {
		let css = format!(".page{{padding:{}px;gap:4px}}", index % 17);
		let mut update = Update {
			rev: index as u64 + 1,
			entry: ENTRY.into(),
			..Update::default()
		};

		update.styles = style_update(&css);
		app.engine.apply_update(update);
		assert_eq!(app.texts()[0], "値 1");
	});
}

/// コンパイラを毎回起動せず、CSS の更新だけを組み立てる。
fn style_update(css: &str) -> Vec<ruvo_protocol::Style> {
	vec![ruvo_protocol::Style {
		id: STYLE.into(),
		css: css.into(),
	}]
}

/// 検出の仕組みそのものを確かめる。わざと値をためるアプリは失敗しなければならない。
/// ためる値は QuickJS 側にあり、増加は RSS でしか分からないので、Linux と macOS で試す。
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
#[ignore = "長時間試験"]
fn detector_reports_a_deliberate_leak() {
	const CHILD: &str = "RUVO_ENDURANCE_LEAK_CHILD";

	// 確保器が保持する大量の空き領域を、後続の測定に持ち込まない。
	// 検出器自身が RSS の増加を理由に停止したことまで確かめる。
	if std::env::var_os(CHILD).is_none() {
		let output = std::process::Command::new(std::env::current_exe().unwrap())
			.args([
				"--ignored",
				"--exact",
				"detector_reports_a_deliberate_leak",
				"--nocapture",
			])
			.env(CHILD, "1")
			.output()
			.unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);

		assert!(
			!output.status.success() && stderr.contains("leak: RSS が "),
			"RSS の増加を検出できませんでした。{} {stderr}",
			String::from_utf8_lossy(&output.stdout)
		);
		return;
	}

	let source = COUNTER.replace(
		"onPress={() => count.value++}",
		"onPress={() => { count.value++; kept.push(new Array(4096).fill(count.value)); }}",
	);
	let source = source.replace(
		"const count = state(0);",
		"const count = state(0);\n\tconst kept: number[][] = [];",
	);
	let mut app = start(&source, COUNTER_CSS);

	measure("leak", &mut app, |app, _| press(app, "増やす"));
}

/// 仮想化しない1万行の初期表示で増えた Rust の確保量を調べ、画面外の行も読み上げられると確かめる。
#[test]
#[ignore = "単独のプロセスでメモリを計測する"]
fn first_plain_list() {
	let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
	let source = r#"import { Text, View } from "ruvo";
		import "./App.css";
		export default function App() {
			const items = Array.from({ length: 10000 }, (_, i) => "項目 " + i);
			return <View className="list">{items.map((label, i) =>
				<Text className="row" key={i}>{label}</Text>)}</View>;
		}"#;
	let css = ".list{height:300px;overflow:auto}.row{height:40px;flex-shrink:0}";
	let update = compile(source, css);
	let mut app = App::new();
	let start = LIVE.load(Ordering::Relaxed);

	app.engine.apply_update(update);
	app.engine.frame();
	forget_host_records(&mut app);
	let after = LIVE.load(Ordering::Relaxed);
	let nodes = app.engine.semantics();

	assert_eq!(nodes.len(), 10_000);
	assert_eq!(nodes[0].label, "項目 0");
	assert_eq!(nodes[9_999].label, "項目 9999");
	drop(nodes);
	let cleaned = sample(&mut app, 1).rust;

	println!(
		"1万行の Rust 確保量の増分は初回 {} バイト、メモリ警告後 {} バイト",
		after - start,
		cleaned - start
	);
	assert_eq!(app.engine.semantics()[9_999].label, "項目 9999");

	// 画面の幅を何度か変え、現在は使っていない幅の配置が回収されることを確認する。
	for width in [380.0, 420.0, 360.0] {
		app.engine
			.handle(Event::Viewport(Viewport::new(width, 300.0, 1.0)));
		app.engine.frame();
	}

	let visible = app.texts();

	forget_host_records(&mut app);
	let resized = LIVE.load(Ordering::Relaxed);
	let trimmed = sample(&mut app, 2).rust;

	println!(
		"リサイズ後の増分は {} バイト、メモリ警告後 {} バイト",
		resized - start,
		trimmed - start
	);
	assert!(
		trimmed <= cleaned + RUST_LIMIT,
		"古い幅の配置が残っています"
	);
	assert_eq!(visible, app.texts());
	assert_eq!(app.engine.semantics()[9_999].label, "項目 9999");
}
