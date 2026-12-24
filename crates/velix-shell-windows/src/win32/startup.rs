//! Engine と開発サーバーへの接続を始める。
//!
//! 主な機能
//! - 開発版の接続と、届いた更新の適用
//! - 配布版の同梱ファイルの読み込み

use velix_desktop::Host;
#[cfg(feature = "development")]
use velix_desktop::{Connection, LinkEvent};
use velix_platform::{Event, ScriptError, Viewport};
#[cfg(any(feature = "development", feature = "native"))]
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
#[cfg(any(feature = "development", feature = "native"))]
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use super::os::Windows;
#[cfg(feature = "development")]
use super::window::WM_LINK;
use super::window::Window;

/// 動かすアプリ。開発版では、コードを後から受け取る。
pub struct Application {
	#[cfg(not(feature = "development"))]
	bundle: velix_desktop::Bundle,
}

#[cfg(feature = "development")]
impl Application {
	/// 開発版には、先に読むものがない。
	pub fn read() -> Result<Self, String> {
		Ok(Self {})
	}

	/// ウィンドウに表示する名前を返す。
	pub fn name(&self) -> &str {
		"Velix"
	}
}

#[cfg(not(feature = "development"))]
impl Application {
	/// 実行ファイルの隣にある、同梱ファイルだけを読む。
	pub fn read() -> Result<Self, String> {
		let bundle = std::env::current_exe()
			.and_then(|path| velix_desktop::Bundle::read(&path.with_file_name("resources")));

		Ok(Self {
			bundle: bundle.map_err(|error| format!("同梱ファイルを読み込めません: {error}"))?,
		})
	}

	/// ウィンドウに表示する名前を返す。
	pub fn name(&self) -> &str {
		&self.bundle.name
	}
}

impl Window {
	/// Engine を作り、開発時だけサーバーにつなぐ。ウィンドウを作ってから一度だけ呼ぶ。
	pub fn start(&self, application: &Application) {
		let Some(viewport) = self.read_viewport() else {
			self.fail("ウィンドウの大きさを読めません");
			return;
		};

		#[cfg(feature = "native")]
		self.watch_native();

		match self.create_host(viewport, application) {
			Ok(host) => {
				self.host.replace(Some(host));
			}
			Err(error) => {
				self.fail(&format!("Engineを起動できません: {}", error.message));
				return;
			}
		}

		self.viewport.set(Some(viewport));
		// 入力欄を選ぶまで、キーを IME に取られないようにする。
		self.enable_ime(false);

		let state = self.lifecycle.get();
		// SAFETY: このスレッドで入力を受けているウィンドウを調べるだけである。
		let is_focused = unsafe { GetFocus() } == self.handle.get();

		// 表示する前に作るので、入力を受け始めたことは WM_SETFOCUS でも届く。
		self.drive(|host| {
			host.engine.handle(Event::Lifecycle(state));
			host.engine.handle(Event::WindowFocus(is_focused));
		});
	}

	/// 別のスレッドから何か届いたら、自分にメッセージを送って起きる。
	#[cfg(feature = "native")]
	fn watch_native(&self) {
		// ウィンドウの番号は、別のスレッドへ数値として渡す。
		let address = self.handle.get().0 as isize;

		velix_desktop::set_wake(move || {
			// SAFETY: 番号だけを使い、内容には触れない。閉じた後なら失敗するだけである。
			let _ = unsafe {
				PostMessageW(
					Some(HWND(address as *mut _)),
					super::features::WM_NATIVE,
					WPARAM(0),
					LPARAM(0),
				)
			};
		});
	}

	/// 起動を続けられない理由を、端末とウィンドウに表示する。
	fn fail(&self, message: &str) {
		eprintln!("[error] {message}");
		self.show_status(Some(message));
	}

	/// Engine に渡す、Windows の操作を作る。
	fn os(&self) -> Box<Windows> {
		Box::new(Windows {
			window: self.handle.get(),
		})
	}

	/// 開発サーバーにつなぎ、更新を待つ Engine を作る。
	#[cfg(feature = "development")]
	fn create_host(
		&self,
		viewport: Viewport,
		_application: &Application,
	) -> Result<Host, ScriptError> {
		// ウィンドウの番号は、別のスレッドへ数値として渡す。
		let address = self.handle.get().0 as isize;
		let connection = Connection::start("windows", move || {
			// SAFETY: 番号だけを使い、内容には触れない。閉じた後なら失敗するだけである。
			let _ = unsafe {
				PostMessageW(Some(HWND(address as *mut _)), WM_LINK, WPARAM(0), LPARAM(0))
			};
		});

		match connection {
			Ok(connection) => {
				let link = connection.link();

				self.show_status(Some("開発サーバーに接続しています…"));
				self.connection.replace(Some(connection));
				Host::new(self.os(), viewport, Some(link))
			}
			Err(message) => {
				self.fail(&message);
				Host::new(self.os(), viewport, None)
			}
		}
	}

	/// 同梱したアプリを動かす Engine を作る。
	#[cfg(not(feature = "development"))]
	fn create_host(
		&self,
		viewport: Viewport,
		application: &Application,
	) -> Result<Host, ScriptError> {
		Host::new(self.os(), viewport, &application.bundle)
	}

	/// 開発サーバーから届いた出来事を、たまった分だけ処理する。
	#[cfg(feature = "development")]
	pub fn receive_events(&self) {
		while let Some(event) = self.next_event() {
			match event {
				LinkEvent::Connected => self.show_status(Some("最初の画面を待っています…")),
				LinkEvent::Message(json) => {
					self.drive(|host| host.receive(&json));
				}
				// 一度でも表示していれば、つなぎ直す間もその画面を保つ。
				LinkEvent::Disconnected(reason) => {
					eprintln!("[warn] 開発サーバーと切れました: {reason}");
					self.show_status(Some("開発サーバーに接続できません。再接続を待っています…"));
				}
			}
		}
	}

	/// 届いた出来事を1つ取り出す。処理中に終了してもよいように、接続の借用はここで終える。
	#[cfg(feature = "development")]
	fn next_event(&self) -> Option<LinkEvent> {
		self.connection.borrow().as_ref()?.take_event()
	}
}
