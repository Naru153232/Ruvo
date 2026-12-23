//! JavaScriptCore の公開 C API のうち、使うものだけの宣言。
//!
//! 主な機能
//! - JSBase.h、JSContextRef.h、JSObjectRef.h、JSStringRef.h、JSValueRef.h に対応する型と関数

use std::ffi::{c_int, c_void};
use std::ptr;

/// 実体を Rust から見ない型を定義する。
macro_rules! opaque {
	($($name:ident),*) => {$(
		/// JavaScriptCore が持つ値。ポインター越しにだけ使う。
		#[repr(C)]
		pub struct $name {
			_private: [u8; 0],
		}
	)*};
}

opaque!(Context, Value, Text);

/// 実行環境。`JSContextRef` と `JSGlobalContextRef` に対応する。
pub type ContextRef = *mut Context;
/// 値。`JSValueRef` と `JSObjectRef` に対応する。
pub type ValueRef = *mut Value;
/// UTF-16 の文字列。`JSStringRef` に対応する。
pub type TextRef = *mut Text;

// SAFETY: 宣言は JavaScriptCore の公開ヘッダーと一致させている。const の有無は呼び出しの形に
// 影響しない。
unsafe extern "C" {
	pub fn JSGlobalContextCreate(class: *mut c_void) -> ContextRef;
	pub fn JSGlobalContextRelease(context: ContextRef);
	pub fn JSContextGetGlobalObject(context: ContextRef) -> ValueRef;
	pub fn JSGarbageCollect(context: ContextRef);

	pub fn JSEvaluateScript(
		context: ContextRef,
		script: TextRef,
		this: ValueRef,
		source_url: TextRef,
		starting_line: c_int,
		exception: *mut ValueRef,
	) -> ValueRef;

	pub fn JSStringCreateWithCharacters(characters: *const u16, length: usize) -> TextRef;
	pub fn JSStringRelease(text: TextRef);
	pub fn JSStringGetLength(text: TextRef) -> usize;
	pub fn JSStringGetCharactersPtr(text: TextRef) -> *const u16;

	pub fn JSValueMakeString(context: ContextRef, text: TextRef) -> ValueRef;
	pub fn JSValueIsObject(context: ContextRef, value: ValueRef) -> bool;
	pub fn JSValueIsString(context: ContextRef, value: ValueRef) -> bool;
	pub fn JSValueIsNumber(context: ContextRef, value: ValueRef) -> bool;
	pub fn JSValueToNumber(context: ContextRef, value: ValueRef, exception: *mut ValueRef) -> f64;
	pub fn JSValueToStringCopy(
		context: ContextRef,
		value: ValueRef,
		exception: *mut ValueRef,
	) -> TextRef;

	pub fn JSObjectIsFunction(context: ContextRef, object: ValueRef) -> bool;
	pub fn JSObjectGetProperty(
		context: ContextRef,
		object: ValueRef,
		name: TextRef,
		exception: *mut ValueRef,
	) -> ValueRef;
	pub fn JSObjectCallAsFunction(
		context: ContextRef,
		function: ValueRef,
		this: ValueRef,
		count: usize,
		arguments: *const ValueRef,
		exception: *mut ValueRef,
	) -> ValueRef;
}

/// 所有している文字列。破棄すると参照を返す。
pub struct OwnedText(TextRef);

impl OwnedText {
	/// 複製して作る。
	pub fn new(text: &str) -> Self {
		let units: Vec<u16> = text.encode_utf16().collect();
		// SAFETY: units は呼び出しの間だけ有効であればよく、内容は複製される。
		Self(unsafe { JSStringCreateWithCharacters(units.as_ptr(), units.len()) })
	}

	/// JavaScriptCore から受け取った所有権を引き継ぐ。null は `None`。
	///
	/// # Safety
	/// `text` は null か、呼び出し側が解放の責任を持つ有効な文字列であること。
	pub unsafe fn from_raw(text: TextRef) -> Option<Self> {
		// then_some では null でも値が作られ、破棄のときに null を解放してしまう。
		(!text.is_null()).then(|| Self(text))
	}

	/// JavaScriptCore に渡すポインターを返す。`self` より長く使わない。
	pub fn as_ptr(&self) -> TextRef {
		self.0
	}
}

impl std::fmt::Display for OwnedText {
	/// UTF-8 に直して書く。対になっていないサロゲートは U+FFFD にする。
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		// SAFETY: 文字列は self が所有しているので有効である。
		let (data, length) =
			unsafe { (JSStringGetCharactersPtr(self.0), JSStringGetLength(self.0)) };
		if data.is_null() || length == 0 {
			return Ok(());
		}
		// SAFETY: data は length 個の UTF-16 を指し、文字列は作成後に変化しない。
		let units = unsafe { std::slice::from_raw_parts(data, length) };
		f.write_str(&String::from_utf16_lossy(units))
	}
}

impl Drop for OwnedText {
	/// 参照を返す。
	fn drop(&mut self) {
		// SAFETY: 作成時に得た参照を、ここで一度だけ返す。
		unsafe { JSStringRelease(self.0) };
	}
}

/// 例外の受け取り先の初期値。
pub const NO_VALUE: ValueRef = ptr::null_mut();
