//! 通知と許可画面の非同期操作。ホストは OS の完了を受けてから Engine に番号と結果を返す。

use std::sync::Weak;

/// 端末内の通知だけを扱う。投稿する前にホストでも許可状態を確認する。
#[derive(Debug, PartialEq, Eq)]
pub enum NotificationAction {
	Query,
	Request,
	Show { title: String, body: String },
}

/// 許可状態の返答と、OS が投稿を受け付けたことを区別する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationOutcome {
	Prompt,
	Granted,
	Denied,
	Posted,
}

/// ホストから JS の入力 ID を直接使わず、Engine が生成した番号を照合する。
#[derive(Debug)]
pub struct NotificationRequest {
	pub token: u64,
	pub action: NotificationAction,
	/// 中止やアプリ終了で所有者が消えた場合、未着手の表示を止める。OS の回答は撤回しない。
	pub owner: Weak<()>,
}
