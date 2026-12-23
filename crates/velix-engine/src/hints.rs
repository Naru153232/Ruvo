//! 入力欄の属性から、OS の入力の補助への希望を読み取る。
//!
//! 知らない値は、書いていないものとして扱う。

use serde_json::Value;
use velix_platform::{AutoFill, Capitalize, EnterKey, InputHints};

use crate::tree::ElementData;

/// 4つの属性をまとめて読む。
pub fn input_hints(element: &ElementData) -> InputHints {
	InputHints {
		enter_key: element.text("enterKeyHint").and_then(enter_key),
		capitalize: element.text("autoCapitalize").and_then(capitalize),
		autocorrect: element.props.get("autoCorrect").and_then(autocorrect),
		fill: element.text("autoComplete").and_then(fill),
	}
}

/// 確定キーの表示を選ぶ。
fn enter_key(name: &str) -> Option<EnterKey> {
	Some(match name {
		"enter" => EnterKey::Enter,
		"done" => EnterKey::Done,
		"go" => EnterKey::Go,
		"next" => EnterKey::Next,
		"previous" => EnterKey::Previous,
		"search" => EnterKey::Search,
		"send" => EnterKey::Send,
		_ => return None,
	})
}

/// 大文字にする所を選ぶ。
fn capitalize(name: &str) -> Option<Capitalize> {
	Some(match name {
		"none" | "off" => Capitalize::None,
		"sentences" | "on" => Capitalize::Sentences,
		"words" => Capitalize::Words,
		"characters" => Capitalize::Characters,
		_ => return None,
	})
}

/// 自動修正の有無を選ぶ。真偽値のほか、HTML と同じ `on` と `off` を受け取る。
fn autocorrect(value: &Value) -> Option<bool> {
	match value {
		Value::Bool(value) => Some(*value),
		Value::String(value) if value == "on" => Some(true),
		Value::String(value) if value == "off" => Some(false),
		_ => None,
	}
}

/// 自動入力の種類を選ぶ。
fn fill(name: &str) -> Option<AutoFill> {
	Some(match name {
		"off" => AutoFill::Off,
		"username" => AutoFill::Username,
		"current-password" => AutoFill::CurrentPassword,
		"new-password" => AutoFill::NewPassword,
		"one-time-code" => AutoFill::OneTimeCode,
		"name" => AutoFill::Name,
		"given-name" => AutoFill::GivenName,
		"family-name" => AutoFill::FamilyName,
		"email" => AutoFill::Email,
		"tel" => AutoFill::Phone,
		"url" => AutoFill::Url,
		"organization" => AutoFill::Organization,
		"street-address" => AutoFill::StreetAddress,
		"address-level1" => AutoFill::Region,
		"address-level2" => AutoFill::City,
		"postal-code" => AutoFill::PostalCode,
		"country-name" => AutoFill::Country,
		"cc-number" => AutoFill::CardNumber,
		_ => return None,
	})
}
