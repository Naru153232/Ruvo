//! 同じ一時保存先を開いた別々の JavaScript 実行環境による更新を確かめる。

mod common;
use common::App;
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_storage::FileStorage;
use std::time::{Duration, Instant};

/// 同じ保存先に独立の実行環境を作る。
fn client(dir: &tempfile::TempDir, id: &str) -> App<QuickJsEngine> {
	let root = tempfile::tempdir().unwrap();
	let code = r#"
		import { Button, state, openDatabase } from "ruvo";
		const tasks = openDatabase("app").table<{ title: string }>("tasks");

		/** 操作の段階をラベルに表示する。 */
		export default function App() {
			const label = state("start");

			/** 初回に読んだ後、追加、削除を順番に行う。 */
			async function act(): Promise<void> {
				try {
					if (label.value === "start") {
						label.value = "rows-" + (await tasks.find()).map(x => x.id).join(",");
					} else if (label.value === "saved") {
						label.value = await tasks.delete("CLIENT") ? "removed" : "missing";
					} else {
						await tasks.put("CLIENT", { title: "milk" });
						label.value = "saved";
					}
				} catch (e) {
					label.value = "error " + String(e);
				}
			}

			return <Button onPress={act}>{label.value}</Button>;
		}
	"#
	.replace("CLIENT", id);

	std::fs::write(root.path().join("App.tsx"), code).unwrap();
	let program = Compiler::new(root.path(), "App.tsx").build_all().unwrap();
	let store = FileStorage::new(dir.path().to_owned(), "review");
	let mut app = App::with_storage(QuickJsEngine::new().unwrap(), store);

	app.engine.apply_update(program.into_update(1));
	assert_eq!(app.texts(), ["start"]);
	app
}

/// 1操作の終了を待つ。ファイル書き込みが重ならない場合にも更新を保つ。
fn step(client: &mut App<QuickJsEngine>) -> String {
	let before = client.texts().join("");

	if before == "start" {
		assert!(client.key("Tab"));
	}

	assert!(client.key("Enter"));
	let start = Instant::now();

	loop {
		client.advance(5.0);
		assert!(client.errors().is_empty(), "{:?}", client.errors());
		let text = client.texts().join("");

		if text != before {
			return text;
		}

		assert!(start.elapsed() < Duration::from_secs(5), "{before:?}");
		std::thread::sleep(Duration::from_millis(1));
	}
}

/// 先に読んだ空の表で、別の実行環境の追加を消さない。
#[test]
fn committed_insert_must_survive_later_independent_insert() {
	let dir = tempfile::tempdir().unwrap();
	let mut a = client(&dir, "A");
	let mut b = client(&dir, "B");

	assert_eq!(step(&mut a), "rows-");
	assert_eq!(step(&mut b), "rows-");
	assert_eq!(step(&mut a), "saved");
	assert_eq!(step(&mut b), "saved");
	drop((a, b));
	assert_eq!(step(&mut client(&dir, "C")), "rows-A,B");
}

/// ほかで削除した行を、古い表の追加時に復活させない。
#[test]
fn committed_delete_must_survive_later_independent_insert() {
	let dir = tempfile::tempdir().unwrap();
	let mut a = client(&dir, "A");

	assert_eq!(step(&mut a), "rows-");
	assert_eq!(step(&mut a), "saved");
	let mut b = client(&dir, "B");

	assert_eq!(step(&mut b), "rows-A");
	assert_eq!(step(&mut a), "removed");
	assert_eq!(step(&mut b), "saved");
	drop((a, b));
	assert_eq!(step(&mut client(&dir, "C")), "rows-B");
}

/// 8 組の独立した JS と保存スレッドで同時に操作し、毎回新しい実行環境で全行を照合する。
#[test]
fn concurrent_changes_across_engines() {
	let dir = tempfile::tempdir().unwrap();
	let names = ["A", "B", "C", "D", "E", "F", "G", "H"];
	let mut clients: Vec<_> = names.iter().map(|id| client(&dir, id)).collect();

	for app in &mut clients {
		assert_eq!(step(app), "rows-");
	}

	for expected in ["saved", "removed", "saved", "removed"] {
		for app in &mut clients {
			assert!(app.key("Enter"));
		}

		let start = Instant::now();

		loop {
			let mut done = 0;

			for app in &mut clients {
				app.advance(5.0);
				assert!(app.errors().is_empty(), "{:?}", app.errors());
				let text = app.texts().join("");

				assert!(!text.starts_with("error"), "{text}");

				if text == expected {
					done += 1;
				}
			}

			if done == clients.len() {
				break;
			}

			assert!(start.elapsed() < Duration::from_secs(20));
			std::thread::sleep(Duration::from_millis(1));
		}

		let read = step(&mut client(&dir, "reader"));
		let mut ids: Vec<_> = read
			.strip_prefix("rows-")
			.unwrap()
			.split_terminator(',')
			.collect();

		ids.sort_unstable();

		if expected == "saved" {
			assert_eq!(ids, names);
		} else {
			assert!(ids.is_empty(), "{read}");
		}
	}
}
