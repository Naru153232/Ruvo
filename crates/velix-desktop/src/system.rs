//! Windows と Linux の `velix/system`。電池、省電力、通信の状態を、専用のスレッドで読む。
//!
//! OS の通知は使わず、受け手がいる間だけ 2 秒ごとに読み直し、変わったときに知らせる。
//! 明るさや設定画面などの手続きは使えないと答える。

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use velix_platform::{DeviceError, NativeCall, ServiceReply};

use crate::background::Conditions;
use crate::native::{Outcome, deliver};

/// 機能の名前。
pub(crate) const MODULE: &str = "system";
/// 読み直す間隔。
const INTERVAL: Duration = Duration::from_secs(2);

static CONDITIONS: OnceLock<Conditions> = OnceLock::new();
static WORKER: OnceLock<Sender<(u64, NativeCall)>> = OnceLock::new();

/// ホストの OS の調べ方を覚える。
pub(crate) fn set_conditions(conditions: Conditions) {
	let _ = CONDITIONS.set(conditions);
}

/// 呼び出しを読み取りのスレッドに渡す。スレッドは最初の呼び出しで作る。
pub(crate) fn start(token: u64, call: NativeCall) {
	let worker = WORKER.get_or_init(|| {
		let (sender, receiver) = mpsc::channel();

		thread::spawn(move || run(&receiver));
		sender
	});

	if worker.send((token, call)).is_err() {
		deliver(Outcome::Reply(token, Err(DeviceError::Unavailable)));
	}
}

/// 呼び出しを処理し、見ている値があれば間隔ごとに読み直す。
fn run(receiver: &Receiver<(u64, NativeCall)>) {
	// 見ている名前と、最後に送った値。
	let mut watching: BTreeMap<&'static str, Value> = BTreeMap::new();

	loop {
		let received = if watching.is_empty() {
			receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
		} else {
			receiver.recv_timeout(INTERVAL)
		};

		match received {
			Ok((token, call)) => {
				let result = handle(&call, &mut watching)
					.map(|value| ServiceReply::Json(value.to_string()));

				deliver(Outcome::Reply(token, result));
			}
			Err(RecvTimeoutError::Timeout) => {}
			Err(RecvTimeoutError::Disconnected) => return,
		}

		for (topic, last) in &mut watching {
			if let Some(value) = read(topic)
				&& value != *last
			{
				emit(topic, &value);
				*last = value;
			}
		}
	}
}

/// 続けて届く値として、画面のスレッドに渡す。
fn emit(topic: &str, value: &Value) {
	deliver(Outcome::Event {
		module: MODULE.to_owned(),
		name: topic.to_owned(),
		data: value.to_string(),
	});
}

/// 手続きを一つ実行する。
fn handle(
	call: &NativeCall,
	watching: &mut BTreeMap<&'static str, Value>,
) -> Result<Value, DeviceError> {
	let args: Value = serde_json::from_str(&call.args).map_err(|_| DeviceError::Invalid)?;
	let topic = match args["topic"].as_str() {
		Some("battery") => Some("battery"),
		Some("power") => Some("power"),
		Some("connectivity") => Some("connectivity"),
		_ => None,
	};

	match call.method.as_str() {
		"battery" | "power" | "connectivity" => read(&call.method).ok_or(DeviceError::Unavailable),
		"watch" => {
			let topic = topic.ok_or(DeviceError::Unavailable)?;
			let value = read(topic).ok_or(DeviceError::Unavailable)?;

			// 始めた時点の値も送る。
			emit(topic, &value);
			watching.insert(topic, value);
			Ok(Value::Null)
		}
		"unwatch" => {
			if let Some(topic) = topic {
				watching.remove(topic);
			}

			Ok(Value::Null)
		}
		_ => Err(DeviceError::Unavailable),
	}
}

/// 今の値を SDK の形にする。
fn read(topic: &str) -> Option<Value> {
	let conditions = CONDITIONS.get()?;

	match topic {
		"battery" => {
			let (level, state) = (conditions.battery)();

			Some(json!({ "level": level, "state": state }))
		}
		"power" => Some(json!({
			"lowPowerMode": (conditions.low_power)(),
			"thermalState": "unknown",
		})),
		"connectivity" => Some(json!({
			"connected": (conditions.online)(),
			"expensive": false,
			"constrained": false,
			"interfaces": [],
		})),
		_ => None,
	}
}
