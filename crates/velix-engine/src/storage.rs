//! SDK の設定操作をホストに渡す。値を画面の更新、開発サーバーやデバッグログには流さない。

use serde_json::{Value, json};
use velix_platform::{
	JsEngine, Platform, STORAGE_IN_FLIGHT, ScriptError, StorageError, StorageOp, StorageResult,
	Time,
};

use crate::script;

/// JS 側の番号に対応する Promise だけを完了する。
fn reply(
	js: &mut impl JsEngine,
	now: Time,
	id: u64,
	result: StorageResult,
) -> Result<(), ScriptError> {
	let message = match result {
		Ok(value) => json!({"id":id, "value":value}),
		Err(error) => json!({"id":id, "error":error.code()}),
	};
	script::dispatch(js, now, 0, "storageResult", &message)?;
	Ok(())
}

/// JS 由来のデータを検査してから、ホストが所有する型に変換する。
fn operation(args: &[Value]) -> Result<StorageOp, StorageError> {
	let strings = |i: usize| {
		args.get(i)
			.and_then(Value::as_str)
			.ok_or(StorageError::Invalid)
	};
	let method = strings(0)?;
	let key = strings(1)?;
	let value = if method == "set" { strings(2)? } else { "" };
	StorageOp::validate_pair(key, value)?;
	match (method, args.len()) {
		("get", 2) => Ok(StorageOp::Get(key.to_owned())),
		("set", 3) => Ok(StorageOp::Set(key.to_owned(), value.to_owned())),
		("remove", 2) => Ok(StorageOp::Remove(key.to_owned())),
		_ => Err(StorageError::Invalid),
	}
}

/// 一件を受理する。拒否の場合は待機を始めず呼び出し元に理由を伝える。
pub(super) fn request(
	platform: &mut impl Platform,
	js: &mut impl JsEngine,
	id: u64,
	args: &[Value],
) -> Result<(), ScriptError> {
	if id == 0 || id > (1 << 53) - 1 {
		return Ok(());
	}
	if let [Value::String(method)] = args
		&& method == "cancel"
	{
		if let Some(store) = platform.storage() {
			store.cancel(id);
		}
		return Ok(());
	}
	let result = operation(args).and_then(|op| {
		platform
			.storage()
			.ok_or(StorageError::Unavailable)?
			.submit(id, op)
	});
	if let Err(error) = result {
		reply(js, platform.now(), id, Err(error))?;
	}
	Ok(())
}

/// 作業中だけ短いタイマーを登録し、連続する再描画で完了確認を先延ばしにしない。
pub(super) fn next_wake(platform: &mut impl Platform, scheduled: Option<Time>) -> Option<Time> {
	if platform.storage()?.pending() {
		Some(scheduled.unwrap_or_else(|| platform.now() + 4.0))
	} else {
		None
	}
}

/// 一度に処理する件数を制限し、受け取った結果を順番に通知する。
pub(super) fn poll(
	platform: &mut impl Platform,
	js: &mut impl JsEngine,
) -> Result<(), ScriptError> {
	for _ in 0..STORAGE_IN_FLIGHT {
		let Some((id, result)) = platform.storage().and_then(|store| store.poll()) else {
			break;
		};
		reply(js, platform.now(), id, result)?;
	}
	Ok(())
}
