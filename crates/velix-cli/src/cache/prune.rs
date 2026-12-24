//! 内容を検査した古いホストを、利用者が指定した容量に達するまで選ぶ。
//! 対象は engines 直下の既知のホストだけ。ビルド中間物やプロジェクトには触れない。

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use super::guard;
use super::list::{Folder, Manifest, folders};
use super::usage::display;
use crate::platform::Platform;

/// 更新日の比較には、再利用時に書き換えないマニフェストの保存日を使う。
#[derive(Debug)]
struct Entry {
	folder: Folder,
	manifest: Manifest,
	created: SystemTime,
}

/// OS の収集処理が生成する名前だけを扱う。旧版の保存名も個別に識別する。
fn known(platform: &str, artifact: &str) -> bool {
	matches!(
		(platform, artifact),
		(
			"android",
			"Velix.apk" | "velix-android" | "libvelix_shell_android.so"
		) | ("ios" | "macos", "Velix.app")
			| ("macos", "velix-shell-macos")
			| ("linux", "velix-shell-linux")
			| ("windows", "velix-shell-windows.exe")
			| ("web", "velix-web")
			| (
				"headless",
				"velix-shell-headless" | "velix-shell-headless.exe"
			)
	)
}

/// 保存したホストと記録以外のファイルが一つでもあれば、その場所は整理しない。
fn checked(folder: &Folder) -> Result<(Manifest, SystemTime)> {
	let dir = &folder.path;

	ensure!(dir.symlink_metadata()?.is_dir(), "保存先を確認できません");
	let manifest = Manifest::read(dir, true)?;

	ensure!(
		known(folder.platform, &manifest.artifact),
		"管理外の成果物です"
	);

	for child in fs::read_dir(dir)? {
		let name = child?.file_name();

		ensure!(
			name == "manifest.json" || name == manifest.artifact.as_str(),
			"管理外のファイルがあります"
		);
	}

	let created = dir.join("manifest.json").symlink_metadata()?.modified()?;

	Ok((manifest, created))
}

/// 整理の前に対象全体を検査する。破損があったときは、正常なホストも含めて残す。
fn inspect(base: &Path, only: Option<Platform>) -> Result<Vec<Entry>> {
	let mut items = Vec::new();

	for folder in folders(base, only)? {
		let (manifest, created) = checked(&folder)
			.with_context(|| format!("{} {} を整理できません", folder.platform, folder.key))?;

		items.push(Entry {
			folder,
			manifest,
			created,
		});
	}

	Ok(items)
}

#[derive(Debug, Serialize)]
struct Candidate {
	platform: &'static str,
	key: String,
	bytes: u64,
	target: String,
	artifact: String,
	features: Option<String>,
	optimize: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Plan {
	limit_bytes: u64,
	before_bytes: u64,
	after_bytes: u64,
	protected: usize,
	candidates: Vec<Candidate>,
}

/// 対象、CPU、成果物、機能と最適化ごとに最新を一つ確保し、それ以外を古い順に選ぶ。
fn select(items: &mut [Entry], limit: u64) -> Result<Plan> {
	items.sort_by_key(|item| item.created);
	let mut groups = HashSet::new();
	let mut eligible = Vec::new();
	let mut total = 0u64;

	for item in items.iter().rev() {
		let data = &item.manifest;

		total = total
			.checked_add(data.size)
			.context("合計容量が上限を超えました")?;
		let group = (
			item.folder.platform,
			&data.target,
			&data.artifact,
			&data.features,
			&data.optimize,
		);

		if !groups.insert(group) {
			eligible.push(item);
		}
	}

	let mut plan = Plan {
		limit_bytes: limit,
		before_bytes: total,
		after_bytes: total,
		protected: groups.len(),
		candidates: Vec::new(),
	};

	for item in eligible.into_iter().rev() {
		if plan.after_bytes <= limit {
			break;
		}

		plan.candidates.push(Candidate {
			platform: item.folder.platform,
			key: item.folder.key.clone(),
			bytes: item.manifest.size,
			target: item.manifest.target.clone(),
			artifact: item.manifest.artifact.clone(),
			features: item.manifest.features.clone(),
			optimize: item.manifest.optimize.clone(),
		});
		plan.after_bytes -= item.manifest.size;
	}

	Ok(plan)
}

/// 排他ロック中に候補を再検査し、記録が変わっていない場合だけ削除する。
fn apply(plan: &Plan, items: &[Entry]) -> Result<()> {
	let mut candidates = plan.candidates.iter().peekable();

	for item in items {
		let Some(next) = candidates.peek() else { break };
		let dir = &item.folder;

		if (dir.platform, &dir.key) != (next.platform, &next.key) {
			continue;
		}

		let (data, time) = checked(dir)?;

		ensure!(
			item.manifest == data && item.created == time,
			"検査中にホストが変更されました"
		);
		fs::remove_dir_all(&dir.path)
			.with_context(|| format!("{} {} の削除に失敗しました", dir.platform, dir.key))?;
		candidates.next();
	}

	ensure!(candidates.next().is_none(), "整理候補が見つかりません");
	Ok(())
}

/// 実行前後の容量、最新世代の数、候補、保護のために目標値に届かない場合を明示する。
pub(super) fn run(
	base: &Path,
	only: Option<Platform>,
	limit: u64,
	execute: bool,
	json: bool,
) -> Result<()> {
	// 開始時に保存先がなければ、その直後に別のプロセスが作っても今回の対象にはしない。
	let (_lease, mut items) = if guard::directory(base)? {
		let lease = guard::lock(base, execute)?;

		(Some(lease), inspect(base, only)?)
	} else {
		(None, Vec::new())
	};
	let plan = select(&mut items, limit)?;

	if execute {
		apply(&plan, &items)?;
	}

	show(&plan, execute, json)
}

/// 候補の種類と目標を超えた量も示し、実行前の確認を容易にする。
fn show(plan: &Plan, execute: bool, json: bool) -> Result<()> {
	let limit = plan.limit_bytes;
	let over = plan.after_bytes.saturating_sub(limit);

	if json {
		let mut report = serde_json::to_value(plan)?;

		report["applied"] = execute.into();
		report["overLimitBytes"] = over.into();
		println!("{report}");
	} else {
		let action = if execute { "削除済み" } else { "候補" };

		for item in &plan.candidates {
			println!(
				"{action} {:<9} {}  {:>11}  {} {}",
				item.platform,
				item.key,
				display(item.bytes),
				item.features.as_deref().unwrap_or("旧版"),
				item.optimize.as_deref().unwrap_or("")
			);
		}

		println!(
			"ホスト合計 {} → {} • 目標 {} • 最新 {} 件を保護",
			display(plan.before_bytes),
			display(plan.after_bytes),
			display(limit),
			plan.protected
		);
		println!(
			"{action} {} 件、計 {} ({} B)",
			plan.candidates.len(),
			display(plan.before_bytes - plan.after_bytes),
			plan.before_bytes - plan.after_bytes
		);

		if over > 0 {
			println!("最新のホストを残すため {over} バイト超過します");
		}

		if !execute {
			println!("削除は行っていません。実行時は同じ指定に --apply を加えます。");
		}
	}

	Ok(())
}
