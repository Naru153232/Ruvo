//! アプリのJSの読み込みと呼び出し。

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use velix_platform::{JsEngine, NodeId, ScriptError, Time};
use velix_protocol::Module;

use crate::sourcemap::original_position;

/// モジュールの1行目の前に付ける文字列。行番号がずれないように改行を入れない。
const PREFIX: &str = concat!(
	"(({setTimeout,setInterval,clearTimeout,clearInterval,requestAnimationFrame,cancelAnimationFrame})=>",
	"function(__import,__export,__exportStar,__importAsync){\"use strict\";"
);

/// JSがためた結果。
#[derive(Debug, Default, Deserialize)]
pub struct Output {
	/// 画面の変更。1つ目が命令の名前。
	pub ops: Vec<Vec<Value>>,
	pub logs: Vec<(String, String)>,
	errors: Vec<Failure>,
	/// 次のタイマーの時刻。
	pub wake: Option<Time>,
	/// 次に描く前に呼ぶ処理があるか。
	pub frame: bool,
}

/// JSで起きた例外。
#[derive(Debug, Deserialize)]
struct Failure {
	message: String,
	module: Option<String>,
	line: Option<u32>,
	column: Option<u32>,
}

/// 読み込んだモジュールを管理する。
#[derive(Default)]
pub struct Scripts {
	current: HashMap<String, Module>,
	/// 構文の誤りで読み込めず、次の更新でもう一度試すもの。
	failed: Vec<Module>,
}

/// 共通の土台を評価する。
pub fn start(js: &mut impl JsEngine) -> Result<(), ScriptError> {
	let source = concat!(
		"(() => {\n",
		include_str!("bootstrap.js"),
		include_str!("scope.js"),
		include_str!("development.js"),
		"installVelixRuntime(developmentModules);\n})();"
	);

	js.eval("velix:bootstrap", source)
}

/// 土台の関数を呼ぶ。土台は例外を外へ出さないので、失敗はJSエンジン自体の問題を表す。
fn call(js: &mut impl JsEngine, function: &str, argument: &Value) -> Result<String, ScriptError> {
	js.call(function, &argument.to_string())
}

/// イベントを渡し、アプリが処理したかを返す。
pub fn dispatch(
	js: &mut impl JsEngine,
	now: Time,
	id: NodeId,
	kind: &str,
	payload: &Value,
) -> Result<bool, ScriptError> {
	let event = json!({ "now": now, "id": id, "type": kind, "payload": payload });

	Ok(call(js, "event", &event)? == "true")
}

/// 時刻を渡して、タイマー(`tick`)か描画前の処理(`frame`)を動かす。
pub fn advance(js: &mut impl JsEngine, function: &str, now: Time) -> Result<(), ScriptError> {
	call(js, function, &json!(now)).map(drop)
}

impl Scripts {
	/// モジュールを反映する。すべて評価できたら `true` を返す。失敗したものは次の更新まで残す。
	pub fn apply(
		&mut self,
		js: &mut impl JsEngine,
		entry: &str,
		modules: Vec<Module>,
		removed: &[String],
		reset_state: bool,
	) -> Result<bool, ScriptError> {
		let mut waiting = std::mem::take(&mut self.failed);

		waiting.retain(|old| {
			!removed.contains(&old.id) && !modules.iter().any(|new| new.id == old.id)
		});
		waiting.extend(modules);
		let mut first_error = None;
		let mut changed = false;

		for module in waiting {
			// 同じコードなら評価し直さない。再接続で全件が届いても状態が残る。
			if self
				.current
				.get(&module.id)
				.is_some_and(|old| old.code == module.code)
			{
				continue;
			}

			let name = serde_json::to_string(&module.id).expect("文字列は必ずJSONにできる");
			let source = format!(
				"globalThis.__velixHost.define({name},{PREFIX}{}\n}}));",
				module.code
			);
			let shift = source.find(PREFIX).unwrap_or(0) + PREFIX.len();

			match js.eval(&module.id, &source) {
				Ok(()) => {
					changed = true;
					self.current.insert(module.id.clone(), module);
				}
				Err(mut error) => {
					error.module = Some(module.id.clone());
					unshift(&mut error, shift as u32);
					locate(&mut error, module.map.as_deref());
					first_error.get_or_insert(error);
					self.failed.push(module);
				}
			}
		}

		if let Some(error) = first_error {
			return Err(error);
		}

		let before = self.current.len();

		self.current.retain(|id, _| !removed.contains(id));
		let known = self.current.len() != before;

		if !reset_state && !changed && !known && !self.has_pending_retry(js, entry)? {
			return Ok(true);
		}

		let argument = json!({ "entry": entry, "removed": removed, "reset": reset_state });

		Ok(call(js, "apply", &argument)? == "true")
	}

	/// 前の更新で評価に失敗し、変更がなくても評価し直す必要があるかを返す。
	fn has_pending_retry(&self, js: &mut impl JsEngine, entry: &str) -> Result<bool, ScriptError> {
		Ok(call(js, "isStale", &json!(entry))? == "true")
	}

	/// JSがためた結果を受け取る。
	pub fn drain(&self, js: &mut impl JsEngine) -> Result<(Output, Vec<ScriptError>), ScriptError> {
		let text = js.call("drain", "")?;
		let mut output: Output = serde_json::from_str(&text).map_err(|error| ScriptError {
			message: format!("JSの結果を読めません: {error}"),
			..ScriptError::default()
		})?;
		let errors = std::mem::take(&mut output.errors);
		let errors = errors.into_iter().map(|failure| self.resolve(failure));
		let errors = errors.collect();

		Ok((output, errors))
	}

	/// 例外の位置を、元のソースの位置にする。
	fn resolve(&self, failure: Failure) -> ScriptError {
		let mut error = ScriptError {
			message: failure.message,
			module: failure.module,
			line: failure.line,
			column: failure.column,
		};
		let module = error.module.as_ref().and_then(|id| self.current.get(id));

		if let Some(module) = module {
			let name = serde_json::to_string(&module.id).expect("文字列は必ずJSONにできる");
			let shift = "globalThis.__velixHost.define(,".len() + name.len() + PREFIX.len();

			unshift(&mut error, shift as u32);
			locate(&mut error, module.map.as_deref());
		}

		error
	}
}

/// 1行目の列から、前に付けた文字列の長さを引く。
fn unshift(error: &mut ScriptError, shift: u32) {
	if error.line == Some(1)
		&& let Some(column) = &mut error.column
	{
		*column = column.saturating_sub(shift).max(1);
	}
}

/// ソースマップで位置を置き換える。対応する位置がなければそのまま残す。
fn locate(error: &mut ScriptError, map: Option<&str>) {
	let position = error
		.line
		.and_then(|line| original_position(map?, line, error.column));

	if let Some((line, column)) = position {
		error.line = Some(line);
		error.column = Some(column);
	}
}
