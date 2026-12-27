//! OS の警告、選択、メニューの表示。

/// 表示の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKind {
	/// 画面の中央の警告や確認。
	Alert,
	/// 画面の下から出る、操作の一覧。
	Sheet,
	/// 指定した位置から出るメニュー。
	Menu,
}

/// ボタンの役割。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogRole {
	Normal,
	/// やめる。OS が決めた位置に置く。
	Cancel,
	/// 元に戻せない操作。
	Destructive,
}

/// ボタンかメニューの項目。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogButton {
	pub label: String,
	pub role: DialogRole,
	pub disabled: bool,
	/// メニューの項目に、選択中の印を付ける。
	pub checked: bool,
}

/// 警告の中の、1行の入力欄。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DialogInput {
	pub value: String,
	pub placeholder: String,
	/// 入力した文字を隠す。
	pub secure: bool,
}

/// 表示の依頼。
#[derive(Clone, Debug, PartialEq)]
pub struct DialogRequest {
	/// 結果を返すときに付ける番号。
	pub id: u32,
	pub kind: DialogKind,
	/// 空なら出さない。
	pub title: String,
	pub message: String,
	pub buttons: Vec<DialogButton>,
	/// 外側を押すか戻る操作で閉じられるか。
	pub cancelable: bool,
	pub input: Option<DialogInput>,
	/// メニューを出す位置と、iPad で操作の一覧が指す位置。論理ピクセル。
	pub at: Option<[f32; 2]>,
}

/// 利用者の答え。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DialogAnswer {
	/// 押したボタンの番号。選ばずに閉じたら None。
	pub button: Option<usize>,
	/// 入力欄の文字。入力欄がなければ空。
	pub text: String,
}

/// ホストが OS の表示を使える種類。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DialogSupport {
	pub alert: bool,
	pub sheet: bool,
	pub menu: bool,
}
