//! Java の Native クラスから呼ばれる JNI の入口。
//!
//! 主な機能
//! - Java に渡す番号と [`Host`] の対応
//! - 引数と戻り値の変換
//! - Java のクリップボードと、UI スレッドへの通知の呼び出し
//!
//! Java にはポインターではなく番号を渡す。知らない番号や、作ったのと別のスレッドからの
//! 呼び出しは、何もせずに戻る。panic は Java の例外になり、JNI の境界を越えない。

#[cfg(feature = "camera")]
mod camera;
#[cfg(feature = "media")]
mod media;
#[cfg(feature = "services")]
mod service;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Once;

use jni::errors::{Error, Result, ThrowRuntimeExAndDefault};
use jni::objects::{JByteArray, JClass, JFloatArray, JIntArray, JObject, JString};
use jni::refs::Global;
use jni::sys::{jboolean, jfloat, jint, jlong};
use jni::{Env, EnvUnowned, JValue, JavaVM, jni_mangle, jni_sig, jni_str};
use ruvo_engine::{EditCommand, SelectionEnd};
#[cfg(feature = "haptics")]
use ruvo_platform::Impact;
use ruvo_platform::{
	DeviceError, DeviceSupport, Fold, Lifecycle, LogLevel, Rect, ScreenOptions, ScreenOrientation,
	StatusBarContent,
};

use crate::host::Host;
use crate::keys;
use crate::motion::{self, Motion, Pointer, wheel};
use crate::output::ENCODED_SIZE;
use crate::picture::upright;
use crate::services::{Image, Services, Surface};
use crate::viewport::WindowMetrics;

/// Java の HostCallbacks への参照。
type Callbacks = Global<JObject<'static>>;

thread_local! {
	/// 動いているホスト。UI スレッドにだけある。
	static HOSTS: RefCell<HashMap<jlong, Rc<RefCell<Host>>>> = RefCell::default();
	/// 最後に渡した番号。0 は「なし」を表す。
	static LAST_ID: Cell<jlong> = const { Cell::new(0) };
}

/// 番号のホストに処理をさせる。ホストがないか、既に処理中なら `None`。
fn with_host<R>(id: jlong, action: impl FnOnce(&mut Host) -> R) -> Option<R> {
	let host = HOSTS.with_borrow(|hosts| hosts.get(&id).cloned())?;
	let mut host = host.try_borrow_mut().ok()?;

	Some(action(&mut host))
}

/// 記録を出す。Android 以外（テスト）では標準エラー出力に書く。
fn write_log(level: LogLevel, message: &str) {
	#[cfg(target_os = "android")]
	crate::window::log(level, message);
	#[cfg(not(target_os = "android"))]
	eprintln!("[{level:?}] {message}");
}

/// Java を通して OS の機能を使う。
struct JavaServices {
	vm: JavaVM,
	callbacks: Callbacks,
}

impl JavaServices {
	/// Java のメソッドを呼ぶ。例外は記録して捨て、`None` を返す。
	fn call<R>(&self, action: impl FnOnce(&mut Env, &JObject<'static>) -> Result<R>) -> Option<R> {
		let result = self
			.vm
			.attach_current_thread(|env| action(env, self.callbacks.as_ref()));

		result
			.inspect_err(|error: &Error| {
				write_log(
					LogLevel::Error,
					&format!("Java の呼び出しに失敗しました: {error}"),
				);
			})
			.ok()
	}
}

impl Services for JavaServices {
	/// logcat に出す。
	fn log(&self, level: LogLevel, message: &str) {
		write_log(level, message);
	}

	/// 起動時にアプリ専用ディレクトリを一度取得する。JS 側には共有しない。
	#[cfg(any(feature = "storage", feature = "files"))]
	fn storage_directory(&self) -> Option<std::path::PathBuf> {
		self.call(|env, callbacks| {
			let value = env.call_method(
				callbacks,
				jni_str!("storageDirectory"),
				jni_sig!(() -> java.lang.String),
				&[],
			)?;
			let object = value.l()?;

			if object.is_null() {
				return Ok(None);
			}

			let text = env.cast_local::<JString>(object)?;

			Ok(Some(std::path::PathBuf::from(text.try_to_string(env)?)))
		})?
	}

	/// クリップボードを読む。OS が利用者に読み取りを知らせることがある。
	fn read_clipboard(&self) -> Option<String> {
		self.call(|env, callbacks| {
			let value = env.call_method(
				callbacks,
				jni_str!("readClipboard"),
				jni_sig!(() -> java.lang.String),
				&[],
			)?;
			let object = value.l()?;

			if object.is_null() {
				return Ok(None);
			}

			let text = env.cast_local::<JString>(object)?;

			text.try_to_string(env).map(Some)
		})?
	}

	/// ホストの対応状況を一度の JNI 呼び出しで取得する。
	fn device_support(&self) -> DeviceSupport {
		let bits = self
			.call(|env, callbacks| {
				env.call_method(
					callbacks,
					jni_str!("deviceSupport"),
					jni_sig!(() -> jint),
					&[],
				)?
				.i()
			})
			.unwrap_or_default();

		DeviceSupport {
			clipboard_write: bits & 1 != 0,
			haptics: cfg!(feature = "haptics") && bits & 2 != 0,
		}
	}

	/// 番号の意味は HostCallbacks.java の setScreen と同じ。
	fn set_screen(&self, options: ScreenOptions) {
		let content = match options.status_bar_content {
			StatusBarContent::Auto => 0,
			StatusBarContent::Light => 1,
			StatusBarContent::Dark => 2,
		};
		let orientation = match options.orientation {
			ScreenOrientation::Auto => 0,
			ScreenOrientation::Portrait => 1,
			ScreenOrientation::Landscape => 2,
		};

		self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("setScreen"),
				jni_sig!((jboolean, jint, jint, jboolean) -> void),
				&[
					JValue::Bool(options.status_bar_hidden),
					JValue::Int(content),
					JValue::Int(orientation),
					JValue::Bool(options.keep_awake),
				],
			)?
			.v()
		});
	}

	/// URL を開くアプリがなければ拒否とする。
	fn open_url(&self, url: &str) -> std::result::Result<(), DeviceError> {
		let accepted = self.call(|env, callbacks| {
			let url = env.new_string(url)?;

			env.call_method(
				callbacks,
				jni_str!("openUrl"),
				jni_sig!((java.lang.String) -> jboolean),
				&[JValue::Object(&url)],
			)?
			.z()
		});

		accepted
			.ok_or(DeviceError::Io)?
			.then_some(())
			.ok_or(DeviceError::Denied)
	}

	/// クリップボードに書く。Java が返す拒否と JNI の失敗を区別する。
	fn write_clipboard(&self, text: &str) -> std::result::Result<(), DeviceError> {
		let accepted = self.call(|env, callbacks| {
			let text = env.new_string(text)?;

			env.call_method(
				callbacks,
				jni_str!("writeClipboard"),
				jni_sig!((java.lang.String) -> jboolean),
				&[JValue::Object(&text)],
			)?
			.z()
		});

		accepted
			.ok_or(DeviceError::Io)?
			.then_some(())
			.ok_or(DeviceError::Denied)
	}

	/// 動作環境だけを調べる。位置の許可を要求しない。
	#[cfg(feature = "location")]
	fn supports_location(&self) -> bool {
		self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("supportsLocation"),
				jni_sig!(() -> jboolean),
				&[],
			)?
			.z()
		})
		.unwrap_or(false)
	}

	/// Java が返す許可状態を検証する。
	#[cfg(feature = "location")]
	fn location_permission(
		&self,
	) -> std::result::Result<ruvo_platform::LocationPermission, DeviceError> {
		use ruvo_platform::LocationPermission::*;

		match self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("locationPermission"),
				jni_sig!(() -> jint),
				&[],
			)?
			.i()
		}) {
			Some(0) => Ok(Prompt),
			Some(1) => Ok(Granted),
			Some(2) => Ok(Denied),
			Some(3) => Ok(Unknown),
			Some(4) => Err(DeviceError::Unavailable),
			_ => Err(DeviceError::Io),
		}
	}

	/// 呼び出しから戻るまでは結果を返さず、ホスト番号で結果を対応付ける。
	#[cfg(feature = "location")]
	fn start_location(&self, token: u64) -> std::result::Result<(), DeviceError> {
		let accepted = self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("startLocation"),
				jni_sig!((jlong) -> jboolean),
				&[JValue::Long(token as i64)],
			)?
			.z()
		});

		accepted
			.ok_or(DeviceError::Io)?
			.then_some(())
			.ok_or(DeviceError::Busy)
	}

	/// まだ終わっていない同じ番号の処理だけを止める。
	#[cfg(feature = "location")]
	fn cancel_location(&self, token: u64) {
		self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("cancelLocation"),
				jni_sig!((jlong) -> void),
				&[JValue::Long(token as i64)],
			)?
			.v()
		});
	}

	/// Java が返すビットを対応状況にする。
	#[cfg(feature = "services")]
	fn service_support(&self) -> ruvo_platform::ServiceSupport {
		service::support(self)
	}

	/// 依頼を Java の窓口に渡す。
	#[cfg(feature = "services")]
	fn start_service(
		&self,
		token: u64,
		request: ruvo_platform::ServiceRequest,
		scope: &str,
	) -> std::result::Result<(), DeviceError> {
		service::start(self, token, request, scope)
	}

	/// 依頼を取り消す。
	#[cfg(feature = "services")]
	fn cancel_service(&self, token: u64) {
		service::cancel(self, token);
	}

	/// 再生を含む構成かを Java に問い合わせる。
	#[cfg(feature = "media")]
	fn supports_media(&self) -> bool {
		media::available(self)
	}

	/// 準備を Java に頼む。
	#[cfg(feature = "media")]
	fn open_media(
		&self,
		id: u64,
		source: &ruvo_platform::MediaSource,
	) -> std::result::Result<(), DeviceError> {
		media::open(self, id, source)
	}

	/// 開いた再生に指示する。
	#[cfg(feature = "media")]
	fn control_media(&self, id: u64, command: ruvo_platform::MediaCommand) {
		media::control(self, id, command);
	}

	/// 動画の表示を置き換える。
	#[cfg(feature = "video")]
	fn set_overlays(&self, values: &[f64]) {
		media::set_overlays(self, values);
	}

	/// アプリの UI 部品を置き直す。
	#[cfg(feature = "native")]
	fn set_native_views(&self, json: &str) {
		self.call(|env, callbacks| {
			let text = env.new_string(json)?;

			env.call_method(
				callbacks,
				jni_str!("setNativeViews"),
				jni_sig!((java.lang.String) -> void),
				&[JValue::Object(&text)],
			)?
			.v()
		});
	}

	/// システムの撮影機能の有無を返す。
	#[cfg(feature = "camera")]
	fn supports_camera(&self) -> bool {
		camera::available(self)
	}

	/// UI スレッドでの撮影を予約する。
	#[cfg(feature = "camera")]
	fn start_capture(&self, token: u64) -> std::result::Result<(), DeviceError> {
		camera::start(self, token)
	}

	/// 予約または結果待ちを取り消す。
	#[cfg(feature = "camera")]
	fn cancel_capture(&self, token: u64) {
		camera::cancel(self, token);
	}

	/// 実行中のアプリで通知サービスが利用できるかを調べる。
	#[cfg(feature = "notifications")]
	fn supports_notifications(&self) -> bool {
		self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("supportsNotifications"),
				jni_sig!(() -> jboolean),
				&[],
			)?
			.z()
		})
		.unwrap_or(false)
	}

	/// タイトルと本文は JNI のローカル参照で渡し、結果は別の UI イベントで受け取る。
	#[cfg(feature = "notifications")]
	fn start_notification(
		&self,
		request: ruvo_platform::NotificationRequest,
	) -> std::result::Result<(), DeviceError> {
		use ruvo_platform::NotificationAction::*;
		// 値のない項目は、空の文字列、-1 のバッジ、0 の日時で渡す。
		let empty = ("", "", "", "", -1, 0);
		let (action, (title, body, id, link, badge, at)) = match &request.action {
			Query => (0, empty),
			Request => (1, empty),
			Show { title, body } => (2, (title.as_str(), body.as_str(), "", "", -1, 0)),
			Post(notice) => (
				3,
				(
					notice.title.as_str(),
					notice.body.as_str(),
					notice.id.as_deref().unwrap_or(""),
					notice.link.as_deref().unwrap_or(""),
					notice.badge.map_or(-1, |count| count as i32),
					notice.at.unwrap_or(0) as i64,
				),
			),
			Cancel(Some(id)) => (4, ("", "", id.as_str(), "", -1, 0)),
			Cancel(None) => (5, empty),
			Badge(count) => (6, ("", "", "", "", *count as i32, 0)),
		};
		let accepted = self.call(|env, callbacks| {
			let title = env.new_string(title)?;
			let body = env.new_string(body)?;
			let id = env.new_string(id)?;
			let link = env.new_string(link)?;

			env.call_method(
				callbacks,
				jni_str!("startNotification"),
				jni_sig!(
					(
						jlong,
						jint,
						java.lang.String,
						java.lang.String,
						java.lang.String,
						java.lang.String,
						jint,
						jlong
					) -> jboolean
				),
				&[
					JValue::Long(request.token as i64),
					JValue::Int(action),
					JValue::Object(&title),
					JValue::Object(&body),
					JValue::Object(&id),
					JValue::Object(&link),
					JValue::Int(badge),
					JValue::Long(at),
				],
			)?
			.z()
		});

		accepted
			.ok_or(DeviceError::Io)?
			.then_some(())
			.ok_or(DeviceError::Busy)
	}

	/// 遅れて届く OS の返事は、共通側も同じ番号で照合する。
	#[cfg(feature = "notifications")]
	fn cancel_notification(&self, token: u64) {
		self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("cancelNotification"),
				jni_sig!((jlong) -> void),
				&[JValue::Long(token as i64)],
			)?
			.v()
		});
	}

	/// ウィジェットを置ける端末かを調べる。
	#[cfg(feature = "widgets")]
	fn supports_widgets(&self) -> bool {
		self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("supportsWidgets"),
				jni_sig!(() -> jboolean),
				&[],
			)?
			.z()
		})
		.unwrap_or(false)
	}

	/// Java が返す番号を、更新の結果に直す。
	#[cfg(feature = "widgets")]
	fn update_widget(&self, name: &str, content: &str) -> std::result::Result<(), DeviceError> {
		let code = self.call(|env, callbacks| {
			let name = env.new_string(name)?;
			let content = env.new_string(content)?;

			env.call_method(
				callbacks,
				jni_str!("updateWidget"),
				jni_sig!((java.lang.String, java.lang.String) -> jint),
				&[JValue::Object(&name), JValue::Object(&content)],
			)?
			.i()
		});

		match code {
			Some(0) => Ok(()),
			Some(1) => Err(DeviceError::Invalid),
			_ => Err(DeviceError::Io),
		}
	}

	/// OS の定数への変換をビューに任せる。
	#[cfg(feature = "haptics")]
	fn impact(&self, style: Impact) -> std::result::Result<(), DeviceError> {
		let number = match style {
			Impact::Light => 0,
			Impact::Medium => 1,
			Impact::Heavy => 2,
			Impact::Selection => 3,
			Impact::Success => 4,
			Impact::Warning => 5,
			Impact::Error => 6,
		};
		let accepted = self.call(|env, callbacks| {
			env.call_method(
				callbacks,
				jni_str!("impact"),
				jni_sig!((jint) -> jboolean),
				&[JValue::Int(number)],
			)?
			.z()
		});

		accepted
			.ok_or(DeviceError::Io)?
			.then_some(())
			.ok_or(DeviceError::Denied)
	}

	/// Android の機能で画像を読む。
	fn decode_image(&self, data: &[u8]) -> Option<Image> {
		let (image, orientation) = self.call(|env, callbacks| {
			let data = env.byte_array_from_slice(data)?;
			let size = JIntArray::new(env, 5)?;
			let pixels = env.call_method(
				callbacks,
				jni_str!("decodeImage"),
				jni_sig!((data: [jbyte], size: [jint]) -> [jbyte]),
				&[JValue::Object(&data), JValue::Object(&size)],
			)?;
			let pixels = pixels.l()?;

			if pixels.is_null() {
				return Ok(None);
			}

			let pixels = env.cast_local::<JByteArray>(pixels)?;
			let bytes = env.convert_byte_array(&pixels)?;

			// 大きな写真では、向きを直す間に同じ画素を何枚も持たないよう、ここで手放す。
			env.delete_local_ref(pixels);

			let mut values = [0; 5];

			size.get_region(env, 0, &mut values)?;
			let [width, height, orientation, natural_width, natural_height] = values;
			let sides = u16::try_from(width).ok().zip(u16::try_from(height).ok());

			Ok(sides.map(|(width, height)| {
				let image = Image {
					width,
					height,
					pixels: bytes,
					// 縮める前の大きさを書かない実装では、展開した大きさを使う。
					natural: ruvo_platform::Size {
						width: natural_width.max(width.into()) as f32,
						height: natural_height.max(height.into()) as f32,
					},
				};

				(image, orientation)
			}))
		})??;

		Some(upright(image, orientation))
	}
}

/// panic の場所を logcat に出す。Android では標準エラー出力が捨てられる。
fn install_panic_hook() {
	static INSTALLED: Once = Once::new();
	INSTALLED.call_once(|| {
		std::panic::set_hook(Box::new(|info| {
			write_log(LogLevel::Error, &format!("内部エラー: {info}"));
		}));
	});
}

/// 配列をすべて読む。
fn floats<const N: usize>(env: &Env, array: &JFloatArray) -> Result<[f32; N]> {
	let mut values = [0.0; N];

	array.get_region(env, 0, &mut values)?;
	Ok(values)
}

/// ウィンドウの状態を読む。並びは Native.java の metrics と同じ。
fn metrics(
	env: &Env,
	array: &JFloatArray,
	dark: jboolean,
	reduced_motion: jboolean,
) -> Result<WindowMetrics> {
	let [
		width,
		height,
		density,
		left,
		top,
		right,
		bottom,
		ime_bottom,
		font_scale,
		high_contrast,
		fold_left,
		fold_top,
		fold_width,
		fold_height,
		fold_state,
		fold_separating,
	] = floats(env, array)?;

	let fold = (fold_state != 0.0).then_some(Fold {
		bounds: Rect {
			x: fold_left,
			y: fold_top,
			width: fold_width,
			height: fold_height,
		},
		half_opened: fold_state == 2.0,
		separating: fold_separating != 0.0,
	});

	Ok(WindowMetrics {
		width,
		height,
		density,
		bars: [left, top, right, bottom],
		ime_bottom,
		font_scale,
		dark,
		reduced_motion,
		high_contrast: high_contrast != 0.0,
		fold,
	})
}

#[cfg(feature = "development")]
/// ホストを作り、番号を返す。失敗したら、理由を持つ RuntimeException を投げる。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn create<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	callbacks: JObject<'a>,
	config: JString<'a>,
	values: JFloatArray<'a>,
	dark: jboolean,
	reduced_motion: jboolean,
	language: JString<'a>,
) -> jlong {
	env.with_env(|env| -> std::result::Result<jlong, CreateError> {
		install_panic_hook();
		let metrics = metrics(env, &values, dark, reduced_motion)?;
		let config = match config.is_null() {
			true => None,
			false => Some(config.try_to_string(env)?),
		};
		let language = language.try_to_string(env)?;
		let vm = env.get_java_vm()?;
		let services = Rc::new(JavaServices {
			vm: vm.clone(),
			callbacks: env.new_global_ref(&callbacks)?,
		});
		let notifier = JavaServices {
			vm,
			callbacks: env.new_global_ref(&callbacks)?,
		};
		// 通信用のスレッドから呼ばれる。Java 側が UI スレッドに渡し直す。
		let notify = move || {
			notifier.call(|env, callbacks| {
				let name = jni_str!("onServerEvent");

				env.call_method(callbacks, name, jni_sig!(() -> void), &[])?;
				Ok(())
			});
		};
		let host = Host::new(services, config.as_deref(), &metrics, &language, notify)?;

		Ok(register(host))
	})
	.resolve::<ThrowText>()
}

/// 作成したホストをこの UI スレッドに登録し、Java 側には番号だけを渡す。
fn register(host: Host) -> jlong {
	let id = LAST_ID.get() + 1;

	LAST_ID.set(id);
	HOSTS.with_borrow_mut(|hosts| hosts.insert(id, Rc::new(RefCell::new(host))));
	id
}

/// APK の assets から読み込んだ内容で起動する。開発用の設定や通知は受け取らない。
#[cfg(not(feature = "development"))]
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn create_app<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	callbacks: JObject<'a>,
	script: JByteArray<'a>,
	resources: JByteArray<'a>,
	values: JFloatArray<'a>,
	dark: jboolean,
	reduced_motion: jboolean,
	language: JString<'a>,
) -> jlong {
	env.with_env(|env| -> std::result::Result<jlong, CreateError> {
		install_panic_hook();
		let metrics = metrics(env, &values, dark, reduced_motion)?;
		let language = language.try_to_string(env)?;
		let services = Rc::new(JavaServices {
			vm: env.get_java_vm()?,
			callbacks: env.new_global_ref(&callbacks)?,
		});
		let script = String::from_utf8(env.convert_byte_array(script)?)
			.map_err(|_| CreateError("application.js の文字コードが不正です".to_owned()))?;
		let resources = env.convert_byte_array(resources)?;
		let host = Host::from_files(services, &metrics, &language, &script, &resources)?;

		Ok(register(host))
	})
	.resolve::<ThrowText>()
}

/// ホストを作れない理由。画面に表示する文になる。
struct CreateError(String);

impl From<Error> for CreateError {
	/// JNI の失敗を文にする。
	fn from(error: Error) -> Self {
		Self(error.to_string())
	}
}

impl From<String> for CreateError {
	/// ホストが返した理由をそのまま使う。
	fn from(error: String) -> Self {
		Self(error)
	}
}

/// 理由の文をそのまま RuntimeException にする。
struct ThrowText;

impl jni::errors::ErrorPolicy<jlong, CreateError> for ThrowText {
	type Captures<'unowned: 'method, 'method> = ();

	/// 理由を例外にして投げる。
	fn on_error<'unowned: 'method, 'method>(
		env: &mut Env<'unowned>,
		_captures: &mut (),
		error: CreateError,
	) -> Result<jlong> {
		let message = jni::strings::JNIString::new(error.0);
		// 投げることに成功しても Err が返るので、結果は使わない。
		let _ = env.throw_new(jni_str!("java/lang/RuntimeException"), message);

		Ok(0)
	}

	/// panic を例外にして投げる。内容は panic の処理が logcat に出している。
	fn on_panic<'unowned: 'method, 'method>(
		env: &mut Env<'unowned>,
		captures: &mut (),
		_payload: Box<dyn std::any::Any + Send>,
	) -> Result<jlong> {
		Self::on_error(
			env,
			captures,
			CreateError("Engineの起動中に内部エラーが起きました".to_owned()),
		)
	}
}

/// 値を返さず、JNI も使わない入口をまとめて定義する。
macro_rules! simple_entries {
	($($(#[$doc:meta])* fn $name:ident($($arg:ident: $kind:ty),*) |$host:ident| $body:expr;)*) => {
		$(
			$(#[$doc])*
			#[jni_mangle("dev.ruvo.shell.Native")]
			pub extern "system" fn $name<'a>(
				mut env: EnvUnowned<'a>,
				_class: JClass<'a>,
				id: jlong,
				$($arg: $kind),*
			) {
				env.with_env(|_| -> Result<()> {
					with_host(id, |$host| { $body; });
					Ok(())
				})
				.resolve::<ThrowRuntimeExAndDefault>()
			}
		)*
	};
}

simple_entries! {
	/// 開発サーバーから届いたものを処理する。
	#[cfg(feature = "development")]
	fn receive() |host| host.receive_pending();
	/// 位置情報の応答を UI スレッドで同じアプリに一度だけ渡す。
	#[cfg(feature = "location")]
	fn location_result(token: jlong, code: jint, latitude: f64, longitude: f64,
		accuracy: f64, timestamp: jlong) |host| host.location_result(
			token, code, latitude, longitude, accuracy, timestamp
		);
	/// 再生の変化を、同じビューの Engine に渡す。
	#[cfg(feature = "media")]
	fn media_event(media: jlong, kind: jint, value: f64, width: jint, height: jint) |host| {
		host.media_event(media, kind, value, width, height)
	};
	/// 許可画面や投稿の結果を同じビューに属する Engine だけに伝える。
	#[cfg(feature = "notifications")]
	fn notification_result(token: jlong, code: jint) |host| host.notification_result(token, code);
	/// アプリの状態を伝える。
	fn lifecycle(state: jint) |host| host.lifecycle(match state {
		0 => Lifecycle::Active,
		1 => Lifecycle::Inactive,
		_ => Lifecycle::Background,
	});
	/// ウィンドウのフォーカスを伝える。
	fn window_focus(focused: jboolean) |host| host.window_focus(focused);
	/// 頼まれていた時刻になったことを伝える。
	fn wake() |host| host.wake();
	/// 描いて表示する。
	fn draw() |host| host.draw();
	/// メモリの不足を伝える。
	fn trim_memory(level: jint) |host| host.trim_memory(level);
	/// 画面のキーボードの改行キーか実行キーを伝える。
	fn enter() |host| host.enter();
	/// 確定済みの範囲を変換中に戻す。
	fn set_composing_region(start: jint, end: jint) |host| {
		host.ime(|ime, engine| ime.set_region(engine, start, end))
	};
	/// 変換を確定する。
	fn finish_composing() |host| host.ime(|ime, engine| ime.finish(engine));
	/// 選択範囲を変える。
	fn set_selection(start: jint, end: jint) |host| {
		host.ime(|ime, engine| ime.select(engine, start, end))
	};
	/// キャレットの前後を消す。
	fn delete_surrounding(before: jint, after: jint, code_points: jboolean) |host| {
		host.ime(|ime, engine| ime.delete_surrounding(engine, before, after, code_points))
	};
}

/// ホストを終わらせ、通信と描画面を手放す。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn destroy<'a>(mut env: EnvUnowned<'a>, _class: JClass<'a>, id: jlong) {
	env.with_env(|_| -> Result<()> {
		let host = HOSTS.with_borrow_mut(|hosts| hosts.remove(&id));

		// 一覧を借りたまま破棄しないよう、取り出してから落とす。
		drop(host);
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 画面の状態を伝える。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn resize<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	values: JFloatArray<'a>,
	dark: jboolean,
	reduced_motion: jboolean,
) {
	env.with_env(|env| -> Result<()> {
		let metrics = metrics(env, &values, dark, reduced_motion)?;

		with_host(id, |host| host.resize(&metrics));
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 描画面を渡す。null は、OS に返すことを表す。戻った後は前の描画面に触れない。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn surface<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	surface: JObject<'a>,
) {
	env.with_env(|env| -> Result<()> {
		let window = match surface.is_null() {
			true => None,
			false => window(env, &surface),
		};

		with_host(id, |host| host.set_surface(window));
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// Surface から描画面を作る。
#[cfg(target_os = "android")]
fn window(env: &Env, surface: &JObject) -> Option<Box<dyn Surface>> {
	// SAFETY: env は今のスレッドのもので、surface は呼び出し元が渡した有効な参照である。
	// Native.java がこの引数の型を android.view.Surface に限定している。
	let window = unsafe { crate::window::Window::from_surface(env.get_raw(), surface.as_raw()) };

	Some(Box::new(window?))
}

/// 画素を捨てる描画面。Android 以外の JVM で、描画までの流れを試験するために使う。
#[cfg(not(target_os = "android"))]
struct Discard;

#[cfg(not(target_os = "android"))]
impl Surface for Discard {
	/// 何もしない。
	fn present(
		&mut self,
		_frame: ruvo_render_cpu::Frame<'_>,
	) -> std::result::Result<(), ruvo_platform::RenderError> {
		Ok(())
	}
}

/// Android 以外では、画素を捨てる描画面を返す。
#[cfg(not(target_os = "android"))]
fn window(_env: &Env, _surface: &JObject) -> Option<Box<dyn Surface>> {
	Some(Box::new(Discard))
}

/// 指、ペン、マウスの操作を伝える。並びは Native.java の motion と同じ。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn motion<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	header: JIntArray<'a>,
	pointers: JIntArray<'a>,
	values: JFloatArray<'a>,
) {
	env.with_env(|env| -> Result<()> {
		let mut head = [0; 6];

		header.get_region(env, 0, &mut head)?;
		let [action, index, buttons, action_button, canceled, meta] = head;
		let mut kinds = vec![0; pointers.len(env)?];

		pointers.get_region(env, 0, &mut kinds)?;
		let mut numbers = vec![0.0; values.len(env)?];

		values.get_region(env, 0, &mut numbers)?;
		let [density, width, height, positions @ ..] = numbers.as_slice() else {
			return Ok(());
		};
		// 端末 ID と座標を一対一で対応させ、途中で欠けた入力は捨てる。
		let (kinds, tail) = kinds.as_chunks::<2>();
		let (positions, unused) = positions.as_chunks::<5>();

		if !tail.is_empty() || !unused.is_empty() || kinds.len() != positions.len() {
			return Ok(());
		}

		let pointers = kinds.iter().zip(positions);
		let motion = Motion {
			action,
			index: usize::try_from(index).unwrap_or(usize::MAX),
			buttons,
			action_button,
			canceled: canceled != 0,
			modifiers: keys::modifiers(meta),
			density: *density,
			size: (*width, *height),
			pointers: pointers
				.map(|(kind, position)| Pointer {
					id: kind[0],
					tool: kind[1],
					x: position[0],
					y: position[1],
					pen: motion::pen(kind[1], position[2], position[3], position[4]),
				})
				.collect(),
		};

		with_host(id, |host| host.motion(&motion));
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// ホイールの回転を伝え、使ったかを返す。並びは位置、回転、1回転の長さ、倍率。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn scroll<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	values: JFloatArray<'a>,
) -> jboolean {
	env.with_env(|env| -> Result<jboolean> {
		let [x, y, h, v, factor_x, factor_y, density] = floats(env, &values)?;
		let event = wheel((x, y), (h, v), (factor_x, factor_y), density);

		Ok(with_host(id, |host| host.wheel(event)).unwrap_or(false))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// 物理キーを伝え、使ったかを返す。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn key<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	key_code: jint,
	unicode: jint,
	meta: jint,
	down: jboolean,
	repeat: jint,
) -> jboolean {
	env.with_env(|_| -> Result<jboolean> {
		let used = keys::event(key_code, unicode, meta, down, repeat)
			.and_then(|event| with_host(id, |host| host.key(event, unicode)));

		Ok(used.unwrap_or(false))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// 戻る操作を伝え、アプリが使ったかを返す。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn go_back<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
) -> jboolean {
	env.with_env(|_| -> Result<jboolean> { Ok(with_host(id, Host::go_back).unwrap_or(false)) })
		.resolve::<ThrowRuntimeExAndDefault>()
}

/// 編集メニューの命令を行い、編集中の欄があったかを返す。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn edit<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	command: jint,
) -> jboolean {
	env.with_env(|_| -> Result<jboolean> {
		let command = match command {
			0 => EditCommand::SelectAll,
			1 => EditCommand::Copy,
			2 => EditCommand::Cut,
			3 => EditCommand::Paste,
			4 => EditCommand::Undo,
			5 => EditCommand::Redo,
			_ => return Ok(false),
		};

		Ok(with_host(id, |host| host.edit(command)).unwrap_or(false))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// 文字を確定する。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn commit_text<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	text: JString<'a>,
	cursor: jint,
) {
	env.with_env(|env| -> Result<()> {
		let text = text.try_to_string(env)?;

		with_host(id, |host| {
			host.ime(|ime, engine| ime.commit(engine, &text, cursor));
		});
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 変換中の文字を設定する。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn compose_text<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	text: JString<'a>,
	cursor: jint,
) {
	env.with_env(|env| -> Result<()> {
		let text = text.try_to_string(env)?;

		with_host(id, |host| {
			host.ime(|ime, engine| ime.compose(engine, &text, cursor));
		});
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// アプリを開いたリンクを伝える。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn open_link<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	url: JString<'a>,
) {
	env.with_env(|env| -> Result<()> {
		let url = url.try_to_string(env)?;

		with_host(id, |host| host.open_link(&url));
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 利用者が押した通知を伝える。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn open_notification<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	notification: JString<'a>,
	link: JString<'a>,
) {
	env.with_env(|env| -> Result<()> {
		let notification = notification.try_to_string(env)?;
		let link = link.try_to_string(env)?;

		with_host(id, |host| host.open_notification(&notification, &link));
		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 編集中の欄の文字を返し、範囲を `ranges` に書く。編集中でなければ null。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn text<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	ranges: JIntArray<'a>,
) -> JString<'a> {
	env.with_env(|env| -> Result<JString<'a>> {
		let Some((text, values)) = with_host(id, |host| host.text_state()).flatten() else {
			return Ok(JString::null());
		};

		ranges.set_region(env, 0, &values)?;
		env.new_string(text)
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// Java 側に頼むことを取り出し、`output` に書く。ホストがなければすべて 0 にする。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn take_output<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	output: JIntArray<'a>,
) {
	env.with_env(|env| -> Result<()> {
		let values = with_host(id, |host| host.take_output().encode());

		output.set_region(env, 0, &values.unwrap_or([0; ENCODED_SIZE]))
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 画面の代わりに表示する説明を返す。なければ null。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn status<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
) -> JString<'a> {
	env.with_env(|env| -> Result<JString<'a>> {
		let status = with_host(id, |host| host.status().map(str::to_owned)).flatten();

		status.map_or(Ok(JString::null()), |text| env.new_string(text))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// 表示中の要素を公開する。終了後に一覧を求められたときは null を返す。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn semantics<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
) -> JString<'a> {
	env.with_env(|env| -> Result<JString<'a>> {
		with_host(id, |host| host.accessibility())
			.map_or(Ok(JString::null()), |json| env.new_string(json))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// TalkBack などから届いた操作を、指定したホストが現在も持つ要素にだけ渡す。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn activate<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	node: jlong,
) -> jboolean {
	env.with_env(|_| -> Result<jboolean> {
		Ok(with_host(id, |host| host.activate(node as u64)).unwrap_or(false))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// 支援技術が文字を設定する入力欄の編集を始める。古い要素なら `false`。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn start_editing<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	node: jlong,
) -> jboolean {
	env.with_env(|_| -> Result<jboolean> {
		Ok(with_host(id, |host| host.start_editing(node as u64)).unwrap_or(false))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// 入力欄の外で選んだ文字の両端を `area` に書く。選んでいなければ false。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn text_selection<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	area: JFloatArray<'a>,
) -> jboolean {
	env.with_env(|env| -> Result<jboolean> {
		let Some(values) = with_host(id, |host| host.text_selection()).flatten() else {
			return Ok(false);
		};

		area.set_region(env, 0, &values)?;

		Ok(true)
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// 編集中の欄のキャレットの位置を `area` に書く。編集中でなければ 0 にする。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn caret<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	area: JFloatArray<'a>,
) {
	env.with_env(|env| -> Result<()> {
		let values = with_host(id, |host| host.caret()).flatten();

		area.set_region(env, 0, &values.unwrap_or_default())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 選択範囲のつまみを動かし始める。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn hold_selection<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	start: jboolean,
) {
	let end = if start {
		SelectionEnd::Start
	} else {
		SelectionEnd::End
	};

	env.with_env(|_| -> Result<()> {
		with_host(id, |host| host.hold_selection(end));

		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 動かしているつまみの位置を伝える。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn extend_selection<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	x: jfloat,
	y: jfloat,
) {
	env.with_env(|_| -> Result<()> {
		with_host(id, |host| host.extend_selection(x, y));

		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 入力欄の外の選択をやめる。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn clear_selection<'a>(mut env: EnvUnowned<'a>, _class: JClass<'a>, id: jlong) {
	env.with_env(|_| -> Result<()> {
		with_host(id, |host| host.clear_selection());

		Ok(())
	})
	.resolve::<ThrowRuntimeExAndDefault>();
}

/// 支援技術の増減の操作を、指定したホストが現在も持つスライダーにだけ渡す。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn adjust<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	node: jlong,
	increase: jboolean,
) -> jboolean {
	env.with_env(|_| -> Result<jboolean> {
		let adjusted = with_host(id, |host| host.adjust(node as u64, increase));

		Ok(adjusted.unwrap_or(false))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}

/// アプリが用意した支援技術の操作を伝える。古い要素や、ない名前なら `false`。
#[jni_mangle("dev.ruvo.shell.Native")]
pub extern "system" fn accessibility_action<'a>(
	mut env: EnvUnowned<'a>,
	_class: JClass<'a>,
	id: jlong,
	node: jlong,
	name: JString<'a>,
) -> jboolean {
	env.with_env(|env| -> Result<jboolean> {
		let name = name.try_to_string(env)?;
		let handled = with_host(id, |host| host.accessibility_action(node as u64, &name));

		Ok(handled.unwrap_or(false))
	})
	.resolve::<ThrowRuntimeExAndDefault>()
}
