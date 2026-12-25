//! キャッシュの一覧、保存先全体の容量、古いホストの整理を同じコマンドで選ぶ。

use std::path::Path;

use anyhow::Result;

use super::{guard, list, prune, usage};
use crate::platform::Platform;

/// 容量を指定しなければ、選んだ範囲でホストを合計 1 GiB までにする案を表示する。
const DEFAULT_MIB: u32 = 1024;

/// 既定の一覧と容量測定は読み取り専用。削除は整理と実行の両方を指定した場合だけ。
#[derive(clap::Args)]
pub(crate) struct Options {
	/// ホストの一覧や整理を一つの対象に絞る
	platform: Option<Platform>,
	/// 成果物を保存時のハッシュと照合する
	#[arg(long, conflicts_with_all = ["usage", "prune"])]
	verify: bool,
	/// 全ホストと Cargo の中間生成物のファイル長を集計する
	#[arg(long, conflicts_with_all = ["platform", "prune"])]
	usage: bool,
	/// ビルドの種類ごとに最新を残し、古い順に整理候補を示す（既定 1024 MiB）
	#[arg(long)]
	prune: bool,
	/// 整理後のホスト合計の目標値。0 でも種類ごとの最新は残す
	#[arg(long, requires = "prune", value_name = "MIB")]
	limit_mib: Option<u32>,
	/// 候補を再計算し、検査に合格した古いホストを実際に削除する
	#[arg(long, requires = "prune")]
	apply: bool,
	/// 検査結果を機械で処理できる形にする
	#[arg(long)]
	json: bool,
}

impl Options {
	/// ホストを使用中のプロセスと競合するのは実際に削除するときだけ。
	pub(crate) fn run(self, home: &Path) -> Result<()> {
		let base = home.join("engines");

		if self.prune {
			let limit = u64::from(self.limit_mib.unwrap_or(DEFAULT_MIB)) * 1024 * 1024;

			return prune::run(&base, self.platform, limit, self.apply, self.json);
		}

		let _lease = if guard::directory(&base)? {
			Some(guard::lock(&base, false)?)
		} else {
			None
		};

		if self.usage {
			usage::show(home, self.json)
		} else {
			list(home, self.platform, self.verify, self.json)
		}
	}
}
