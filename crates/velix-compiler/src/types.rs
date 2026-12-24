//! compiler が返す型と診断。

use serde::{Deserialize, Serialize};
use std::fmt;
use velix_protocol::{Asset, Module, Style, Update};

/// 同梱する SDK が必要とするオプション。各ホストが対応する機能だけをビルドする。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NativeFeatures {
	pub storage: bool,
	pub files: bool,
	pub haptics: bool,
	pub notifications: bool,
	pub camera: bool,
	/// アプリ側の設定と合わせて必要な場合だけホストに組み込む。
	pub location: bool,
	/// 通信を行う実装を使うか。
	pub network: bool,
	/// OS の鍵の保管場所を使うか。
	pub secrets: bool,
	pub biometrics: bool,
	pub share: bool,
	/// 利用者が選ぶファイルの画面を使うか。
	pub picker: bool,
	/// クリップボードの読み取りや画像を扱うか。
	pub clipboard: bool,
	/// 音声の再生を使うか。
	pub audio: bool,
	/// 動画の再生と、描画面の上に重ねる表示を使うか。
	pub video: bool,
	/// 設定にウィジェットがある場合だけホストに組み込む。
	pub widgets: bool,
}

/// 配布用 JS と、そのコードから判定したネイティブ機能。
pub struct AppBundle {
	pub code: String,
	pub features: NativeFeatures,
	/// 静的な経路がなく、import() を経由したときだけ評価する ID。解析できない場合は None。
	pub lazy_modules: Option<Vec<String>>,
}

/// velix-protocol の `update` から `rev` を除いたもの。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateSet {
	pub entry: String,
	pub modules: Vec<Module>,
	pub styles: Vec<Style>,
	pub assets: Vec<Asset>,
	pub removed: Vec<String>,
}

impl UpdateSet {
	/// Engine に送るものがなければ true。
	pub fn is_empty(&self) -> bool {
		self.modules.is_empty()
			&& self.styles.is_empty()
			&& self.assets.is_empty()
			&& self.removed.is_empty()
	}

	/// `rev` を付けて protocol の update にする。
	pub fn into_update(self, rev: u64) -> Update {
		Update {
			rev,
			reset_state: false,
			entry: self.entry,
			modules: self.modules,
			styles: self.styles,
			assets: self.assets,
			removed: self.removed,
		}
	}
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
	/// プロジェクトルートからの POSIX 相対パス。
	pub file: String,
	pub message: String,
	/// 1 始まり。
	pub line: Option<u32>,
	/// 1 始まり。文字数で数える。
	pub column: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostics(pub Vec<Diagnostic>);

impl fmt::Display for Diagnostics {
	/// 診断を `file:line:column: message` の行にする。
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		for (i, d) in self.0.iter().enumerate() {
			if i > 0 {
				writeln!(f)?;
			}

			write!(f, "{}", d.file)?;

			if let (Some(l), Some(c)) = (d.line, d.column) {
				write!(f, ":{l}:{c}")?;
			}

			write!(f, ": {}", d.message)?;
		}

		Ok(())
	}
}

impl std::error::Error for Diagnostics {}
