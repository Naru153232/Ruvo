//! iOS と macOS のローカル通知。許可の確認を含む UI 操作はメインキューに集める。

#![cfg(target_vendor = "apple")]

use std::cell::OnceCell;
use std::sync::Arc;

mod settings;

use block2::{DynBlock, RcBlock};
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::rc::{Retained, Weak};
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{ClassType, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_foundation::{NSBundle, NSError, NSObject, NSObjectProtocol, NSString};
use objc2_user_notifications::{
	UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent, UNNotification,
	UNNotificationPresentationOptions as Presentation, UNNotificationRequest,
	UNUserNotificationCenter as Center, UNUserNotificationCenterDelegate,
};
use velix_platform::{DeviceError, NotificationAction, NotificationOutcome, NotificationRequest};

/// OS からのエラー本文や利用者の情報は JS に渡さない。
type Reply = Result<NotificationOutcome, DeviceError>;

define_class!(
	/// 表示中のアプリでもユーザーの設定に沿ったバナーと履歴への掲載を求める。
	// SAFETY: NSObject の初期化と解放をそのまま使う。保持する状態がなく、OS の任意の
	// コールバックスレッドで呼ばれても UI オブジェクトに触れない。
	#[unsafe(super(NSObject))]
	#[name = "VelixLocalNotificationDelegate"]
	struct Delegate;

	// SAFETY: 継承した NSObject が各メソッドの所有権とスレッド条件を満たす。
	unsafe impl NSObjectProtocol for Delegate {}

	// SAFETY: OS が保有する引数はメソッドの実行中だけ借り、どのスレッドでも同期的に返す。
	unsafe impl UNUserNotificationCenterDelegate for Delegate {
		/// 受け取った完了ブロックを同じスレッドで一度だけ呼ぶ。
		// SAFETY: Apple の引数型と順序に合わせ、借りた通知やブロックを保持しない。
		#[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
		fn present(
			&self,
			_center: &Center,
			_notice: &UNNotification,
			finish: &DynBlock<dyn Fn(Presentation)>,
		) {
			finish.call((Presentation::List | Presentation::Banner,));
		}
	}
);

thread_local! {
	/// センターの delegate は弱参照なので、アプリのメインスレッドで一つだけ保持する。
	static DELEGATE: OnceCell<Retained<Delegate>> = const { OnceCell::new() };
}

/// バンドルのない CLI からは通知センターを開けない。照会では許可画面を出さない。
pub fn available() -> bool {
	MainThreadMarker::new().is_some() && NSBundle::mainBundle().bundleIdentifier().is_some()
}

/// 初めて通知が必要になった時点で、メインスレッドでのみセンターに登録する。
fn center(_mtm: MainThreadMarker) -> Retained<Center> {
	let center = Center::currentNotificationCenter();

	DELEGATE.with(|cell| {
		cell.get_or_init(|| {
			// SAFETY: 状態を持たない NSObject 派生型をメインスレッドで new し、返った
			// +1 所有権を Retained に移す。メインスレッド終了まで DELEGATE が所有する。
			let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::class(), new] };

			center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
			delegate
		});
	});
	center
}

/// OS の判定を共通の状態にまとめる。将来の不明な値を許可とみなさない。
fn state(status: UNAuthorizationStatus) -> Reply {
	use NotificationOutcome::*;
	use UNAuthorizationStatus as S;

	match status {
		S::NotDetermined => Ok(Prompt),
		S::Authorized | S::Provisional | S::Ephemeral => Ok(Granted),
		S::Denied => Ok(Denied),
		_ => Err(DeviceError::Unavailable),
	}
}

/// OS のコールバックは任意のスレッドに届くため、メインキューへ戻して寿命を確認する。
struct Job {
	request: NotificationRequest,
	active: Box<dyn Fn(MainThreadMarker) -> bool + Send + Sync>,
	reply: Box<dyn Fn(MainThreadMarker, Reply) + Send + Sync>,
}

impl Job {
	/// 中止と画面の破棄を操作の直前にも反映する。
	fn on_main(self: &Arc<Self>, apply: impl FnOnce(&Arc<Job>, MainThreadMarker) + Send + 'static) {
		let job = self.clone();

		DispatchQueue::main().exec_async(move || {
			if let Some(mtm) = MainThreadMarker::new()
				&& job.request.owner.upgrade().is_some()
			{
				apply(&job, mtm);
			}
		});
	}

	/// 許可を明示的に求めた場合だけ、音とバッジを除いた表示権限を申請する。
	fn ask(self: &Arc<Self>, mtm: MainThreadMarker) {
		let job = self.clone();
		let block = RcBlock::new(move |answer: Bool, error: *mut NSError| {
			let result = if !error.is_null() {
				Err(DeviceError::Io)
			} else if answer.as_bool() {
				Ok(NotificationOutcome::Granted)
			} else {
				Ok(NotificationOutcome::Denied)
			};

			job.on_main(move |job, mtm| (job.reply)(mtm, result));
		});

		center(mtm).requestAuthorizationWithOptions_completionHandler(
			UNAuthorizationOptions::Alert,
			&block,
		);
	}

	/// 許可済みのときだけ同じ識別子で即時投稿する。音、リンク、ユーザー情報は付けない。
	fn post(self: &Arc<Self>, mtm: MainThreadMarker, title: &str, body: &str) {
		let content = UNMutableNotificationContent::new();

		content.setTitle(&NSString::from_str(title));
		content.setBody(&NSString::from_str(body));
		let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
			&NSString::from_str("velix.local"),
			&content,
			None,
		);
		let job = self.clone();
		let block = RcBlock::new(move |error: *mut NSError| {
			let result = if error.is_null() {
				Ok(NotificationOutcome::Posted)
			} else {
				Err(DeviceError::Io)
			};

			job.on_main(move |job, mtm| (job.reply)(mtm, result));
		});

		center(mtm).addNotificationRequest_withCompletionHandler(&request, Some(&block));
	}

	/// OS の現在の設定を使い、拒否後の再申請や暗黙の許可要求を防ぐ。
	fn apply(self: &Arc<Self>, mtm: MainThreadMarker, status: Reply) {
		use NotificationAction::*;
		use NotificationOutcome::*;

		// OS からの照会に時間が掛かった間に、画面が非アクティブになっている場合がある。
		if !matches!(self.request.action, Query) && !(self.active)(mtm) {
			return (self.reply)(mtm, Err(DeviceError::Denied));
		}

		match (&self.request.action, status) {
			(Request, Ok(Prompt)) => self.ask(mtm),
			(Show { title, body }, Ok(Granted)) => self.post(mtm, title, body),
			(Show { .. }, Ok(_)) => (self.reply)(mtm, Err(DeviceError::Denied)),
			(_, other) => (self.reply)(mtm, other),
		}
	}
}

/// 画面は弱参照で借りる。OS の返事を待つ間に閉じた画面や Engine を生かし続けない。
pub fn start<T: MainThreadOnly + Message + 'static>(
	view: &T,
	request: NotificationRequest,
	active: fn(&T) -> bool,
	finish: fn(&T, u64, Reply),
) {
	if request.owner.upgrade().is_none() {
		return;
	}

	let mtm = view.mtm();
	let weak = Arc::new(MainThreadBound::new(
		Weak::from_retained(&view.retain()),
		mtm,
	));
	let screen = weak.clone();
	let token = request.token;
	let job = Arc::new(Job {
		request,
		active: Box::new(move |mtm| screen.get(mtm).load().is_some_and(|view| active(&view))),
		reply: Box::new(move |mtm, result| {
			if let Some(view) = weak.get(mtm).load() {
				finish(&view, token, result);
			}
		}),
	});

	if !available() {
		return job.on_main(|job, mtm| (job.reply)(mtm, Err(DeviceError::Unavailable)));
	}

	// 初回描画の途中で OS の確認を開始せず、アプリの起動処理から抜けてから照会する。
	job.on_main(|job, mtm| settings::lookup(job.clone(), mtm));
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 将来の状態を含めて、未決定、拒否、暫定許可を区別する。
	#[test]
	fn authorization() {
		use NotificationOutcome::*;
		use UNAuthorizationStatus as S;
		assert_eq!(state(S::NotDetermined), Ok(Prompt));
		assert_eq!(state(S::Denied), Ok(Denied));

		for status in [S::Authorized, S::Provisional, S::Ephemeral] {
			assert_eq!(state(status), Ok(Granted));
		}

		assert_eq!(
			state(UNAuthorizationStatus(999)),
			Err(DeviceError::Unavailable)
		);
	}
}
