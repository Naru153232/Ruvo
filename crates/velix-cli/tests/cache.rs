//! 共有の保存先に触れず、実際の CLI で容量表示、候補抽出、排他制御と削除範囲を検査する。

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// この検査の一時領域以外を使わず、JSON と終了コードを取得する。
fn run(root: &Path, args: &[&str]) -> Output {
	Command::new(env!("CARGO_BIN_EXE_velix"))
		.env("VELIX_HOME", root)
		.env("VELIX_LANG", "ja")
		.arg("cache")
		.args(args)
		.arg("--json")
		.output()
		.unwrap()
}

/// CLI が成功して読み取れる JSON を返したことを検査する。
fn report(root: &Path, args: &[&str]) -> Value {
	let result = run(root, args);

	assert!(
		result.status.success(),
		"{}",
		String::from_utf8_lossy(&result.stderr)
	);
	serde_json::from_slice(&result.stdout).unwrap()
}

/// 一世代だけ保存し、時刻を明示してスリープやファイルシステムの時刻精度に依存しないようにする。
fn save(root: &Path, index: u32, size: usize, features: &str, mode: &str) -> PathBuf {
	let dir = root.join("engines/headless").join(format!("{index:032x}"));

	fs::create_dir_all(&dir).unwrap();
	let data = vec![7; size];
	let mut digest = Sha256::new();

	digest.update(b"F");
	digest.update((size as u64).to_le_bytes());
	digest.update(&data);
	let name = "velix-shell-headless";

	fs::write(dir.join(name), &data).unwrap();
	let record = json!({
		"artifact": name, "profile": "release", "target": "test-target",
		"size": size, "sha256": format!("{:x}", digest.finalize()),
		"features": features, "optimize": mode,
	});
	let file = dir.join("manifest.json");

	fs::write(&file, record.to_string()).unwrap();
	File::options()
		.write(true)
		.open(file)
		.unwrap()
		.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1700000000 + index as u64))
		.unwrap();
	dir
}

/// 未作成の保存先は空と表示し、整理を明示しないコマンドによる変更を拒む。
#[test]
fn empty_and_invalid_options_are_read_only() {
	let temp = tempfile::tempdir().unwrap();
	let h = temp.path().join("missing");

	assert_eq!(report(&h, &["--usage"])["bytes"], 0);
	assert_eq!(report(&h, &["--prune"])["candidates"], json!([]));
	assert_eq!(report(&h, &["--verify"])["errors"], 0);

	for args in [
		&["--apply"][..],
		&["--limit-mib", "1"],
		&["--prune", "--usage"],
		&["--prune", "--limit-mib", "-1"],
		&["--usage", "web"],
		&["--prune", "--verify"],
	] {
		assert!(!run(&h, args).status.success(), "{args:?}");
	}

	assert!(!h.exists());
}

/// 一覧の容量はホスト本体だけ、使用量には記録と中間生成物も含む。
#[test]
fn separates_build_areas_and_skips_links() {
	let temp = tempfile::tempdir().unwrap();
	let h = temp.path();
	let entry = save(h, 1, 4, "packaged", "size");
	let record = entry.join("manifest.json").metadata().unwrap().len();

	fs::create_dir_all(h.join("build-size/sub")).unwrap();
	fs::write(h.join("build-size/sub/cargo"), "hello").unwrap();
	fs::write(h.join("other"), "outside").unwrap();
	#[cfg(unix)]
	std::os::unix::fs::symlink(h, h.join("build-size/sub/loop")).unwrap();
	let usage = report(h, &["--usage"]);

	assert_eq!(usage["areas"].as_array().unwrap().len(), 6);
	assert_eq!(usage["areas"][4]["bytes"], 5);
	assert_eq!(usage["areas"][4]["files"], 1);
	#[cfg(unix)]
	assert_eq!(usage["areas"][4]["skipped"], 1);
	assert_eq!(usage["bytes"], record + 9);
	assert_eq!(report(h, &["--verify"])["bytes"], 4);
	assert_eq!(report(h, &["web"])["entries"], json!([]));
}

/// 目標に必要な分だけ古い順に選び、実行時には最新と他の種類を残す。
#[test]
fn protects_latest_for_each_build_and_limits_deletions() {
	let temp = tempfile::tempdir().unwrap();
	let h = temp.path();
	let old = save(h, 1, 128, "packaged", "size");
	let middle = save(h, 2, 256, "packaged", "size");
	let newest = save(h, 3, 1024 * 1024 - 300, "packaged", "size");
	let other = save(h, 4, 10, "packaged", "speed");
	let different = save(h, 5, 10, "packaged,camera", "size");
	let args = ["headless", "--prune", "--limit-mib", "1"];
	let plan = report(h, &args);

	assert_eq!(plan["applied"], false);
	assert_eq!(plan["protected"], 3);
	assert_eq!(plan["beforeBytes"], 1048680);
	assert_eq!(plan["afterBytes"], 1048552);
	assert_eq!(plan["candidates"].as_array().unwrap().len(), 1);
	assert_eq!(plan["candidates"][0]["key"], format!("{:032x}", 1));
	assert!(old.exists());
	assert_eq!(
		report(h, &["web", "--prune", "--limit-mib", "0", "--apply"])["beforeBytes"],
		0
	);
	let result = report(h, &["headless", "--prune", "--limit-mib", "1", "--apply"]);

	assert_eq!(result["candidates"], plan["candidates"]);
	assert!(result["applied"].as_bool().unwrap());
	assert!(!old.exists() && middle.exists());
	let last = report(h, &["--prune", "--limit-mib", "0", "--apply"]);

	assert_eq!(last["overLimitBytes"], 1048296);
	assert!(!middle.exists() && newest.exists() && other.exists() && different.exists());
	assert_eq!(report(h, &["--verify"])["bytes"], last["afterBytes"]);
	assert_eq!(
		report(h, &["--prune", "--limit-mib", "0"])["candidates"],
		json!([])
	);
}

/// 検査の最後で壊れた世代や管理外のファイルに出会っても、先頭の世代を消さない。
#[test]
fn inspects_all_entries_before_removing_any() {
	let temp = tempfile::tempdir().unwrap();
	let h = temp.path();
	let old = save(h, 1, 1, "packaged", "size");
	let new = save(h, 2, 1, "packaged", "size");
	let args = ["--prune", "--limit-mib", "0", "--apply"];

	fs::write(new.join("velix-shell-headless"), [8]).unwrap();
	assert!(!run(h, &args).status.success());
	assert!(old.exists());
	save(h, 2, 1, "packaged", "size");
	fs::write(old.join("note"), "memo").unwrap();
	assert!(!run(h, &args).status.success());
	assert_eq!(fs::read_to_string(old.join("note")).unwrap(), "memo");
	assert!(new.exists());
}

/// 別のプロセスの利用中には、候補を見られても実際には削除できない。
#[cfg(unix)]
#[test]
fn active_session_prevents_pruning() {
	let temp = tempfile::tempdir().unwrap();
	let h = temp.path();
	let old = save(h, 1, 1, "packaged", "size");

	save(h, 2, 1, "packaged", "size");
	let lease = File::open(h.join("engines")).unwrap();

	lease.lock_shared().unwrap();
	assert_eq!(report(h, &["--prune", "--limit-mib", "0"])["afterBytes"], 1);
	let result = run(h, &["--prune", "--limit-mib", "0", "--apply"]);

	assert!(!result.status.success() && old.exists());
	assert!(String::from_utf8_lossy(&result.stderr).contains("使用中"));
	// 並列の試験が fork した子にもハンドルが一瞬残るため、閉じるのではなくロックを外す。
	lease.unlock().unwrap();
	report(h, &["--prune", "--limit-mib", "0", "--apply"]);
	assert!(!old.exists());
}

/// 外部のディレクトリへのリンクを保存先、対象 OS、世代、記録に使えない。
#[cfg(unix)]
#[test]
fn refuses_redirected_paths() {
	use std::os::unix::fs::symlink;

	for part in ["engines", "engines/headless", "generation", "manifest"] {
		let temp = tempfile::tempdir().unwrap();
		let h = temp.path();
		let old = save(h, 1, 1, "packaged", "size");

		save(h, 2, 1, "packaged", "size");
		let path = match part {
			"generation" => old,
			"manifest" => old.join("manifest.json"),
			_ => h.join(part),
		};
		let original = h.join("elsewhere");

		fs::rename(&path, &original).unwrap();
		symlink(&original, &path).unwrap();
		assert!(
			!run(h, &["--prune", "--limit-mib", "0", "--apply"])
				.status
				.success()
		);
		assert!(!run(h, &["--verify"]).status.success());
		assert!(original.exists() && path.is_symlink());
	}
}
