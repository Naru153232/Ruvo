//! Engine の処理が終わった後に、依頼をウィンドウへ反映する。
//!
//! 主な機能
//! - 次の描画と、指定時刻の呼び出しの予約
//! - IME とカーソルへの変更の通知
//! - 画面の描画と表示

use std::time::{Duration, Instant};

use ruvo_desktop::{Host, Requests};
use ruvo_platform::{Cursor, Event, Platform, Time};
use winit::window::CursorIcon;

use super::screen::Screen;
use super::status::Target;

impl Screen {
	/// Engine に処理をさせ、その間に出た依頼を反映する。Engine がなければ `None`。
	pub(super) fn drive<R>(&mut self, action: impl FnOnce(&mut Host) -> R) -> Option<R> {
		let (result, requests) = self.host.as_mut()?.run(action);

		self.apply(requests);
		Some(result)
	}

	/// 依頼をウィンドウに反映する。
	fn apply(&mut self, requests: Requests) {
		if let Some(time) = requests.wake {
			self.schedule_wake(time);
		}

		if let Some(input) = requests.text_input {
			self.set_input(input);
		}

		self.sync_composing();

		if let Some(cursor) = requests.cursor {
			self.set_cursor(cursor);
		}

		if let Some(update) = requests.update {
			match update {
				Ok(()) => self.status.clear(),
				Err(reason) => self.status.fail(&reason),
			}

			self.clock.request_frame();
		}

		if requests.frame {
			self.clock.request_frame();
		}
	}

	/// Engine の時計の時刻を、起こす予約に直す。
	fn schedule_wake(&mut self, time: Option<Time>) {
		let Some(host) = &mut self.host else {
			return;
		};
		let now = host.engine.platform_mut().now();
		// 変換できない値を渡されても、すぐ起こして Engine に決め直させる。
		let delay = time.map(|time| {
			Duration::try_from_secs_f64((time - now).max(0.0) / 1000.0).unwrap_or_default()
		});

		self.clock.wake_after(delay);
	}

	/// 時刻の来た処理をし、次に処理が必要な時刻を返す。
	pub fn tick(&mut self) -> Option<Instant> {
		if self.clock.take_wake() {
			self.drive(|host| host.engine.handle(Event::Wake));
		}

		if !self.hidden && self.clock.take_frame_due() {
			self.window.request_redraw();
		}

		self.clock.next(!self.hidden)
	}

	/// 今の画面を描いて表示する。続きが必要なら、Engine の依頼で次の描画が決まる。
	pub fn draw(&mut self) {
		self.clock.start_frame();
		let mut pixels = std::mem::take(&mut self.pixels);
		let drawn = self.drive(|host| host.draw(&mut pixels)).flatten();
		let (width, height): (u32, u32) = match drawn {
			Some((width, height)) => (width.into(), height.into()),
			// Engine がなくても、説明は白い画面の上に出す。
			None => {
				let bytes = self.size.width as usize * self.size.height as usize * 4;

				pixels.clear();
				pixels.resize(bytes, 255);
				(self.size.width, self.size.height)
			}
		};

		if width > 0 && height > 0 {
			self.status.draw(Target {
				width: width as usize,
				height: height as usize,
				scale: self.scale as f32,
				pixels: &mut pixels,
			});
			self.present(width, height, &pixels);
		}

		self.pixels = pixels;
		self.sync_accessibility();
	}

	/// 描いた画素を表示し、開発サーバーに知らせる。
	fn present(&mut self, width: u32, height: u32, pixels: &[u8]) {
		let result = self.canvas.present(width, height, pixels);

		// 画面に出せなかったときは、表示したとは知らせない。
		#[cfg(feature = "development")]
		if result.is_ok()
			&& let Some(connection) = &self.connection
		{
			connection.presented();
		}

		if let Err(message) = result {
			eprintln!("[error] {message}");
		}
	}

	/// カーソルの形を変える。
	fn set_cursor(&self, cursor: Cursor) {
		let icon = match cursor {
			Cursor::Default | Cursor::None => CursorIcon::Default,
			Cursor::Pointer => CursorIcon::Pointer,
			Cursor::Text => CursorIcon::Text,
			Cursor::Grab => CursorIcon::Grab,
			Cursor::Grabbing => CursorIcon::Grabbing,
			Cursor::NotAllowed => CursorIcon::NotAllowed,
			Cursor::Move => CursorIcon::Move,
			Cursor::Crosshair => CursorIcon::Crosshair,
			Cursor::Wait => CursorIcon::Wait,
			Cursor::ColResize => CursorIcon::ColResize,
			Cursor::RowResize => CursorIcon::RowResize,
		};

		self.window.set_cursor(icon);
		self.window.set_cursor_visible(cursor != Cursor::None);
	}
}
