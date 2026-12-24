//! 描いた画素をウィンドウに表示する。
//!
//! 主な機能
//! - RGBA の画素の、並べ替えなしでの転送
//! - まだ描いていない部分の塗りつぶし

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
	BI_BITFIELDS, BITMAPINFO, BITMAPV4HEADER, BeginPaint, COLOR_WINDOW, DIB_RGB_COLORS, EndPaint,
	FillRect, GetSysColorBrush, PAINTSTRUCT, SetDIBitsToDevice,
};

use super::window::Window;

/// RGBA8 を上の行から並べた画像の形式を返す。
///
/// 1画素を32ビットの数として読むと、赤が最下位になる。GDI には色ごとの位置を伝えれば、
/// 画素を並べ替えずに渡せる。
fn format((width, height): (u16, u16)) -> BITMAPV4HEADER {
	BITMAPV4HEADER {
		bV4Size: size_of::<BITMAPV4HEADER>() as u32,
		bV4Width: width.into(),
		// 負の高さは、上の行から並ぶことを表す。
		bV4Height: -i32::from(height),
		bV4Planes: 1,
		bV4BitCount: 32,
		bV4V4Compression: BI_BITFIELDS,
		bV4RedMask: 0x0000_00ff,
		bV4GreenMask: 0x0000_ff00,
		bV4BlueMask: 0x00ff_0000,
		..Default::default()
	}
}

impl Window {
	/// `WM_PAINT` に答え、最後に描いた画面を表示する。
	pub fn paint(&self) {
		let (width, height) = self.painted.get();
		let (right, bottom) = self.client_size();
		let pixels = self.pixels.borrow();
		let is_ready =
			!pixels.is_empty() && pixels.len() == usize::from(width) * usize::from(height) * 4;
		let shown = if is_ready {
			(width.into(), height.into())
		} else {
			(0, 0)
		};
		// 画像の右と下に残る部分。大きさが合っていれば空になる。
		let rest = [
			RECT {
				left: shown.0,
				top: 0,
				right,
				bottom,
			},
			RECT {
				left: 0,
				top: shown.1,
				right,
				bottom,
			},
		];
		let mut state = PAINTSTRUCT::default();

		// SAFETY: WM_PAINT の処理中に BeginPaint と EndPaint を対で呼ぶ。画素は width × height × 4
		// バイトあることを確かめており、転送が終わるまで借用を続ける。BITMAPV4HEADER は、
		// BITMAPINFO の先頭にある BITMAPINFOHEADER の拡張として、大きさで区別される。
		unsafe {
			let context = BeginPaint(self.handle.get(), &mut state);

			if is_ready {
				let format = format((width, height));

				SetDIBitsToDevice(
					context,
					0,
					0,
					width.into(),
					height.into(),
					0,
					0,
					0,
					height.into(),
					pixels.as_ptr().cast(),
					(&raw const format).cast::<BITMAPINFO>(),
					DIB_RGB_COLORS,
				);
			}

			for area in &rest {
				if area.left < area.right && area.top < area.bottom {
					FillRect(context, area, GetSysColorBrush(COLOR_WINDOW));
				}
			}

			let _ = EndPaint(self.handle.get(), &state);
		}
	}
}
