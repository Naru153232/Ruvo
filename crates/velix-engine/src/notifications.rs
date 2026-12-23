//! 許可の照会、確認画面と投稿を一件ずつ受け付け、OS からの返答を一度だけ JS に渡す。

use std::sync::Arc;

use serde_json::Value;
use velix_platform::{
	DeviceError, JsEngine, NotificationAction, NotificationOutcome, NotificationRequest, Platform,
	ScriptError,
};

use crate::device::{Gesture, reply};

/// 画面が変わっても古い OS の回答を別の Promise に渡さない。
#[derive(Default)]
pub(super) struct Notifications {
	last_token: u64,
	pending: Option<Pending>,
}

/// JS の依頼と OS 用の番号を対応させる。中止時には所有権を手放す。
struct Pending {
	id: u64,
	token: u64,
	posting: bool,
	_owner: Arc<()>,
}

/// JS の型定義を経由しない呼び出しでも、文字列の長さと制御文字を確認する。
fn parse(args: &[Value]) -> Result<NotificationAction, DeviceError> {
	use NotificationAction::*;

	match args {
		[Value::String(method)] if method == "query" => Ok(Query),
		[Value::String(method)] if method == "request" => Ok(Request),
		[
			Value::String(method),
			Value::String(title),
			Value::String(body),
		] if method == "show" => {
			if title.len() > 256 || body.len() > 1024 {
				return Err(DeviceError::TooLarge);
			}

			if title
				.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
				.is_empty()
				|| title
					.chars()
					.any(|c| c.is_ascii_control() || matches!(c, '\u{2028}' | '\u{2029}'))
				|| body.chars().any(|c| c != '\n' && c.is_ascii_control())
			{
				return Err(DeviceError::Invalid);
			}

			Ok(Show {
				title: title.clone(),
				body: body.clone(),
			})
		}
		_ => Err(DeviceError::Invalid),
	}
}

impl Notifications {
	/// 即時拒否を返す。OS が要求を受け付けた場合だけ非同期の完了を待つ。
	pub(super) fn request(
		&mut self,
		platform: &mut impl Platform,
		js: &mut impl JsEngine,
		gesture: &mut Gesture,
		id: u64,
		args: &[Value],
	) -> Result<(), ScriptError> {
		if id == 0 || id > (1 << 53) - 1 {
			return Ok(());
		}

		let same = self.pending.as_ref().is_some_and(|p| p.id == id);

		if let [Value::String(method)] = args
			&& method == "cancel"
		{
			if same && let Some(old) = self.pending.take() {
				platform.cancel_notification(old.token);
			}

			return Ok(());
		}

		if !same && let Err(error) = self.start(platform, gesture, id, args) {
			reply(js, platform.now(), id, Err(error))?;
		}

		Ok(())
	}

	/// 権限確認と通知投稿は実際の押下から合わせて一度だけ。状態照会では権限を求めない。
	fn start(
		&mut self,
		platform: &mut impl Platform,
		gesture: &mut Gesture,
		id: u64,
		args: &[Value],
	) -> Result<(), DeviceError> {
		if !platform.supports_notifications() {
			return Err(DeviceError::Unavailable);
		}

		let action = parse(args)?;

		if action != NotificationAction::Query && !gesture.take_prompt() {
			return Err(DeviceError::Denied);
		}

		if self.pending.is_some() || self.last_token >= i64::MAX as u64 {
			return Err(DeviceError::Busy);
		}

		self.last_token += 1;
		let token = self.last_token;
		let posting = matches!(action, NotificationAction::Show { .. });
		let owner = Arc::new(());

		platform.start_notification(NotificationRequest {
			token,
			action,
			owner: Arc::downgrade(&owner),
		})?;
		self.pending = Some(Pending {
			id,
			token,
			posting,
			_owner: owner,
		});
		Ok(())
	}

	/// 投稿の返事と許可の返事を混同せず、期限切れや二重の通知を無視する。
	pub(super) fn complete(
		&mut self,
		js: &mut impl JsEngine,
		now: velix_platform::Time,
		token: u64,
		result: Result<NotificationOutcome, DeviceError>,
	) -> Result<bool, ScriptError> {
		use NotificationOutcome::*;
		let Some(job) = self.pending.take_if(|job| job.token == token) else {
			return Ok(false);
		};
		let result = result.and_then(|answer| match (job.posting, answer) {
			(true, Posted) => Ok(None),
			(false, Granted) => Ok(Some("granted".to_owned())),
			(false, Prompt) => Ok(Some("prompt".to_owned())),
			(false, Denied) => Ok(Some("denied".to_owned())),
			(true, Denied) => Err(DeviceError::Denied),
			_ => Err(DeviceError::Io),
		});

		reply(js, now, job.id, result)?;
		Ok(true)
	}
}
