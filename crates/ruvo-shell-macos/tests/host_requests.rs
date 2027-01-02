//! Apple 共通の依頼は、OS の表示を起動せずメモリ上の待ち行列だけで確かめる。

#![cfg(target_os = "macos")]

use std::cell::RefCell;

use ruvo_platform::{DialogKind, DialogRequest};

#[derive(Default)]
struct Requests {
	dialogs: Vec<DialogRequest>,
	closed_dialogs: Vec<u32>,
	#[cfg(feature = "camera")]
	capture: ruvo_platform::PendingCapture,
	#[cfg(feature = "camera")]
	images: ruvo_render_cpu::ImageBatch,
}

#[derive(Default)]
struct Host {
	pending: RefCell<Requests>,
}

impl Host {
	ruvo_host_apple::platform_requests!(pending);
}

/// 開くより先に閉じた表示が紛れ込まない。他の表示の順序は変えない。
#[test]
fn cancels_only_the_requested_dialog() {
	let mut host = Host::default();

	for id in 1..=3 {
		host.open_dialog(DialogRequest {
			id,
			kind: DialogKind::Alert,
			title: String::new(),
			message: String::new(),
			buttons: vec![],
			cancelable: true,
			input: None,
			at: None,
			anchor: None,
			popover: None,
			moment: Default::default(),
		});
	}
	host.close_dialog(2);
	let requests = host.pending.take();

	assert_eq!(requests.closed_dialogs, [2]);
	assert_eq!(
		requests.dialogs.iter().map(|r| r.id).collect::<Vec<_>>(),
		[1, 3]
	);
}

/// 撮影を閉じても、すでに描画側が受け取った画像は失わない。
#[cfg(feature = "camera")]
#[test]
fn closing_capture_keeps_its_image() {
	let mut host = Host::default();
	let frame = ruvo_platform::CameraFrame::new(1, 1, vec![0, 0, 0, 255]).unwrap();

	host.start_capture(1).unwrap();
	host.load_camera_image(7, &frame);
	host.cancel_capture(1);
	let requests = host.pending.take();

	assert!(!requests.images.is_empty());
	requests.capture.apply(|_| panic!(), |_| panic!());
}
