//! `velix dev`(サーバー)と実行中のEngine(クライアント)の間で送るメッセージ。
//!
//! ブラウザとモバイルのアプリは接続を待ち受けられないため、CLIがWebSocketサーバーになり、
//! Engineが接続する。複数のEngineが同時に接続できる。1つのテキストフレームに1つのJSONを入れ、
//! `type` で種類を区別する。
//!
//! 1. ホストは起動時に接続先とトークンを受け取る。デスクトップは環境変数 [`DEV_URL_ENV`] と
//!    [`TOKEN_ENV`] を使う。
//! 2. Engineは接続して [`EngineMessage::Hello`] を送る。トークンかバージョンが違えば、
//!    サーバーは切断する。
//! 3. サーバーは [`ServerMessage::Update`] を送る。接続と再接続の直後は全件、以後は変更分だけ。
//!    Engineは1件ごとに [`EngineMessage::Applied`] か [`EngineMessage::Error`] を返す。
//!
//! `rev` のないエラーは、イベント処理中の例外など、更新が原因ではないものを表す。

use serde::{Deserialize, Serialize};

/// `hello` で送るバージョン。互換性のない変更をしたら上げる。
pub const PROTOCOL_VERSION: u32 = 1;

/// 開発サーバーのURLを、デスクトップのホストに渡す環境変数。
pub const DEV_URL_ENV: &str = "VELIX_DEV_URL";

/// 開発サーバーのトークンを、デスクトップのホストに渡す環境変数。
pub const TOKEN_ENV: &str = "VELIX_TOKEN";

/// 同じ開発ホストを使うプロジェクトを区別する値。実際のパスは端末へ送らない。
pub const STORAGE_SCOPE_ENV: &str = "VELIX_STORAGE_SCOPE";

/// アセットを `import` した値の先頭に付く文字。例: `velix-asset:src/logo.png`。
pub const ASSET_PREFIX: &str = "velix-asset:";

/// CLIが送るメッセージ。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ServerMessage {
	Update(Update),
	/// 直前の正常な画面を維持したまま開発用の説明を重ねる。None は説明を消す。
	Diagnostic {
		message: Option<String>,
	},
}

/// 配布アプリの読み取り専用データ。実行コードや開発用接続先を受け付けない。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resources {
	pub styles: Vec<Style>,
	pub assets: Vec<Asset>,
}

/// 変更されたファイルの集まり。idはプロジェクトルートからのPOSIX形式の相対パス。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Update {
	/// 更新ごとに増え、Engineの返事に同じ値が入る。
	pub rev: u64,
	/// スクリプト更新時に既存の state を引き継がずアプリを再評価する。
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub reset_state: bool,
	/// アプリを開始するモジュールのid。
	pub entry: String,
	#[serde(default)]
	pub modules: Vec<Module>,
	/// 空でなければ、すべてのスタイルを優先順位の低い順に並べたもの。変わっていないものも含む。
	/// 空なら、`removed` のもの以外は前のままにする。
	#[serde(default)]
	pub styles: Vec<Style>,
	/// `import` された画像とフォント。
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub assets: Vec<Asset>,
	/// なくなったモジュール、スタイル、アセットのid。
	#[serde(default)]
	pub removed: Vec<String>,
}

/// 変換済みのモジュール。`code` は `__import` と `__export` を使う関数の本体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Module {
	pub id: String,
	pub code: String,
	/// ソースマップ(バージョン3)のJSON文字列。
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub map: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
	pub id: String,
	pub css: String,
}

/// 画像やフォントのファイル。`import` した値は [`ASSET_PREFIX`] の後にidを付けた文字列になる。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Asset {
	pub id: String,
	/// ファイルの中身。JSONではBase64の文字列にする。
	#[serde(with = "base64_data")]
	pub data: Vec<u8>,
}

/// バイト列と、Base64(標準の文字、`=` 埋めあり)の文字列を変換する。
mod base64_data {
	use base64::{Engine, prelude::BASE64_STANDARD};
	use serde::{Deserialize, Deserializer, Serializer, de::Error};

	/// 文字列にする。
	pub fn serialize<S: Serializer>(data: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
		serializer.serialize_str(&BASE64_STANDARD.encode(data))
	}

	/// 文字列から戻す。
	pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
		let text = String::deserialize(deserializer)?;

		BASE64_STANDARD.decode(text).map_err(D::Error::custom)
	}
}

/// Engineが送るメッセージ。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum EngineMessage {
	Hello {
		protocol: u32,
		token: String,
		/// `velix dev <名前>` で使う名前。例: `macos`、`ios`。
		platform: String,
	},
	Applied {
		rev: u64,
		ms: f64,
	},
	/// 更新を含むフレームを描画先に渡したことを通知する。物理画面の走査完了は待たない。
	Presented {
		rev: u64,
	},
	Error(EngineError),
}

/// Engineで起きたエラー。行と列は1から数える。モジュールにソースマップがあれば、
/// 元のソースの位置を表す。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EngineError {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub rev: Option<u64>,
	pub message: String,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub module: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub line: Option<u32>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub column: Option<u32>,
}

impl ServerMessage {
	/// JSONから読み取る。
	pub fn from_json(json: &str) -> serde_json::Result<Self> {
		serde_json::from_str(json)
	}

	/// JSONにする。
	pub fn to_json(&self) -> String {
		serde_json::to_string(self).expect("文字列と数値だけなので失敗しない")
	}
}

impl EngineMessage {
	/// 更新に関係する成功と診断だけを画面用に取り出す。描画通知は診断を消さない。
	pub fn update_result(&self) -> Option<Result<(), String>> {
		match self {
			Self::Applied { .. } => Some(Ok(())),
			Self::Error(error) if error.rev.is_some() => {
				let place = match (&error.module, error.line, error.column) {
					(Some(module), Some(line), Some(column)) => {
						format!("{module}:{line}:{column}\n")
					}
					(Some(module), Some(line), _) => format!("{module}:{line}\n"),
					(Some(module), _, _) => format!("{module}\n"),
					_ => String::new(),
				};

				Some(Err(format!("{place}{}", error.message)))
			}
			_ => None,
		}
	}

	/// 現在のバージョンで接続開始のメッセージを作る。
	pub fn hello(token: impl Into<String>, platform: impl Into<String>) -> Self {
		Self::Hello {
			protocol: PROTOCOL_VERSION,
			token: token.into(),
			platform: platform.into(),
		}
	}

	/// JSONから読み取る。
	pub fn from_json(json: &str) -> serde_json::Result<Self> {
		serde_json::from_str(json)
	}

	/// JSONにする。
	pub fn to_json(&self) -> String {
		serde_json::to_string(self).expect("文字列と数値だけなので失敗しない")
	}
}

impl EngineError {
	/// 位置のないエラーを作る。
	pub fn new(message: impl Into<String>) -> Self {
		Self {
			message: message.into(),
			..Self::default()
		}
	}
}
