//! キーと文字列を扱う非同期ストレージの境界。保存先やスレッドは各ホストが選ぶ。

/// 同時に受け付ける要求数。文字列の上限は UTF-8 のバイト数。
pub const STORAGE_IN_FLIGHT: usize = 64;
pub const STORAGE_KEY_BYTES: usize = 96;
pub const STORAGE_VALUE_BYTES: usize = 64 * 1024;

/// 値や保存先を含まない、アプリから判別可能な失敗の理由。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageError {
	Unavailable,
	Denied,
	Invalid,
	TooLarge,
	Busy,
	Cancelled,
	Corrupt,
	Io,
}

impl StorageError {
	/// SDK に渡す固定の名前。OS のパスやエラー本文を渡さない。
	pub fn code(self) -> &'static str {
		match self {
			Self::Unavailable => "unavailable",
			Self::Denied => "denied",
			Self::Invalid => "invalid",
			Self::TooLarge => "too_large",
			Self::Busy => "busy",
			Self::Cancelled => "cancelled",
			Self::Corrupt => "corrupt",
			Self::Io => "io",
		}
	}
}

/// 読み書きする値を含むため、デバッグ用の文字列変換を実装しない。
pub enum StorageOp {
	Get(String),
	Set(String, String),
	Remove(String),
}

impl StorageOp {
	/// SDK を経由していない依頼も同じ上限で検査する。
	pub fn validate(&self) -> Result<(), StorageError> {
		match self {
			Self::Get(key) | Self::Remove(key) => Self::validate_pair(key, ""),
			Self::Set(key, value) => Self::validate_pair(key, value),
		}
	}

	/// ファイルから取り出したキーと値も、コピーを作らずに検査する。
	pub fn validate_pair(key: &str, value: &str) -> Result<(), StorageError> {
		if key.trim().is_empty() || key.chars().any(char::is_control) {
			return Err(StorageError::Invalid);
		}
		if key.len() > STORAGE_KEY_BYTES || value.len() > STORAGE_VALUE_BYTES {
			return Err(StorageError::TooLarge);
		}
		Ok(())
	}
}

/// 読み取り時は値を返す。未登録のキーと正常終了した書き込みは None。
pub type StorageResult = Result<Option<String>, StorageError>;

/// 送信元の Engine が呼び出しを識別する。完了待ちで UI を止めない。
pub trait StorageBackend {
	/// 指定された ID の作業を受け付ける。受理した作業の結果は後で返す。
	fn submit(&mut self, id: u64, op: StorageOp) -> Result<(), StorageError>;

	/// まだ実行されていない作業を取り消す。
	fn cancel(&mut self, id: u64);

	/// 完了している作業を一件だけ取り出す。待たない。
	fn poll(&mut self) -> Option<(u64, StorageResult)>;

	/// まだ結果を返していない操作があるかを返す。
	fn pending(&self) -> bool;
}
