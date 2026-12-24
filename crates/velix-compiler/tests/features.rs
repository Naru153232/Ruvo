//! 公開 SDK の import と実際に同梱される機能の対応を検査する。

use std::fs;

use velix_compiler::{Compiler, NativeFeatures, UpdateSet};

/// 1 ファイルのアプリを公開 API で変換する。
fn compile(source: &str) -> UpdateSet {
	let root = tempfile::tempdir().unwrap();

	fs::write(root.path().join("app.ts"), source).unwrap();
	Compiler::new(root.path(), "app.ts").build_all().unwrap()
}

/// 参照された実装の有無を確認する。
fn contains(update: &UpdateSet, name: &str) -> bool {
	update.modules.iter().any(|module| module.id == name)
}

/// 名前付き import は別名や型を混ぜても使う実装しか取り込まない。
#[test]
fn device_imports_follow_implementation_modules() {
	let update = compile(
		r#"
		import { Platform as OS, SystemTheme, type ImpactStyle } from "velix/device";
		export const label = OS.name + SystemTheme.current;
	"#,
	);

	assert!(contains(&update, "velix/environment"));
	assert!(!contains(&update, "velix/device"));
	assert!(!contains(&update, "velix/haptics"));
	assert!(!contains(&update, "velix/clipboard"));
	assert_eq!(
		update.package(true, true).unwrap().features,
		NativeFeatures::default()
	);
	let copy = compile(
		r#"
		import { Clipboard as Clip, DeviceError } from "velix/device";
		export const copy = () => Clip.writeText("青").catch(e => e instanceof DeviceError);
	"#,
	);

	assert!(contains(&copy, "velix/clipboard"));
	assert!(contains(&copy, "velix/operation"));
	assert!(!contains(&copy, "velix/haptics"));
	assert!(!contains(&copy, "velix/environment"));
	assert_eq!(
		copy.package(true, true).unwrap().features,
		NativeFeatures {
			clipboard: true,
			..NativeFeatures::default()
		}
	);
}

/// ファイルだけを使うアプリには、設定や触覚の処理を含めない。
#[test]
fn files_are_independent_of_settings() {
	for path in ["velix/device", "velix/files"] {
		let update = compile(&format!(
			r#"import {{ FileSystem as Disk }} from "{path}"; export const names = Disk.list;"#
		));

		assert!(contains(&update, "velix/files"));
		assert!(!contains(&update, "velix/storage"));
		assert_eq!(
			update.package(true, true).unwrap().features,
			NativeFeatures {
				files: true,
				..Default::default()
			}
		);
	}
}

/// 名前空間と再公開では呼び出し先を過小評価しない。
#[test]
fn indirect_imports_keep_the_device_surface() {
	for source in [
		r#"import * as dev from "velix/device"; export const api = dev;"#,
		r#"export { Haptics } from "velix/device";"#,
	] {
		let update = compile(source);

		assert!(contains(&update, "velix/device"), "{source}");
		assert!(contains(&update, "velix/clipboard"), "{source}");
		let bundle = update.package(true, false).unwrap();

		assert!(bundle.features.haptics, "{source}");
		assert!(bundle.features.camera, "{source}");
		assert!(!bundle.features.notifications);
		assert!(!bundle.features.storage);
		assert!(bundle.features.files);
	}
}

/// 代役と型だけの参照は、通知の許可を APK に追加しない。
#[test]
fn explicit_notification_imports_only() {
	let mock = compile(
		r#"
		import { createNotificationMock } from "velix/notification-mock";
		import type { PermissionState } from "velix/notifications";
		export const fake = createNotificationMock("denied" as PermissionState);
	"#,
	);

	assert!(!contains(&mock, "velix/notifications"));
	assert_eq!(
		mock.package(true, false).unwrap().features,
		NativeFeatures::default()
	);
	let real = compile(
		r#"
		import { Permissions } from "velix/notifications";
		export const status = Permissions.query("notifications");
	"#,
	);

	assert_eq!(
		real.package(true, true).unwrap().features,
		NativeFeatures {
			notifications: true,
			..Default::default()
		}
	);
}

/// 型、代役や別の端末操作だけのプロジェクトでは、撮影画面を組み込まない。
#[test]
fn camera_requires_the_implementation() {
	for source in [
		r#"import type { Photo } from "velix/device"; export const x: Photo | null = null;"#,
		r#"import { createCameraMock } from "velix/camera-mock";
		   export const x = createCameraMock("denied");"#,
		r#"import { Platform } from "velix/device"; export const x = Platform;"#,
	] {
		let update = compile(source);

		assert!(!contains(&update, "velix/camera"));
		assert!(!contains(&update, "velix/camera-web"));
		assert!(!update.package(true, true).unwrap().features.camera);
	}

	let real = compile(
		r#"import { Camera as Lens } from "velix/device";
		export const capture = () => Lens.capture();"#,
	);

	assert!(contains(&real, "velix/camera"));

	for minify in [true, false] {
		assert_eq!(
			real.package(true, minify).unwrap().features,
			NativeFeatures {
				camera: true,
				..Default::default()
			}
		);
	}
}

/// 同梱対象の集合が変わる場合、機能判定も同じ集合を使う。
#[test]
fn features_follow_the_final_bundle() {
	let mut update = compile(
		r#"
		import { Haptics as Tap, Platform } from "velix/device";
		import { Storage } from "velix/storage";
		import { Notifications } from "velix/notifications";
		export const api = [Tap, Platform, Storage, Notifications];
	"#,
	);
	let bundle = update.package(true, false).unwrap();

	assert!(bundle.features.haptics && bundle.features.storage && bundle.features.notifications);
	assert!(!bundle.features.files);
	assert!(!contains(&update, "velix/clipboard"));
	let entry = update
		.modules
		.iter_mut()
		.find(|m| m.id == update.entry)
		.unwrap();

	entry.code = "console.log('単独');".into();

	for minify in [true, false] {
		let trimmed = update.package(true, minify).unwrap();

		assert_eq!(trimmed.features, NativeFeatures::default());
		let full = update.package(false, minify).unwrap();

		assert_eq!(full.features, bundle.features);
		assert!(full.code.len() > trimmed.code.len());
	}
}

/// 型、別名、組み込み UI だけの画面から数値補間の実装を外す。
#[test]
fn simple_screens_skip_numeric_motion() {
	let update = compile(
		r#"
		import { Text as T, state, type AnimationHandle, type SpringOptions } from "velix";
		export const view = T;
		export const count = state(0);
	"#,
	);

	assert!(contains(&update, "velix/core"));
	assert!(contains(&update, "velix/app"));
	assert!(!contains(&update, "velix"));
	assert!(!contains(&update, "velix/animation"));

	for tree_shaking in [false, true] {
		let code = update.bundle_with_options(tree_shaking, true).unwrap();

		assert!(!code.contains("velix/animation"));
		assert!(!code.contains("Math.cos("));
	}
}

/// レイアウト部品は使うときだけ含め、画面を先に接続する。
#[test]
fn layout_components_follow_imports() {
	let plain = compile(r#"import { View } from "velix"; export const a = View;"#);

	assert!(!contains(&plain, "velix/layout"));
	let used = compile(r#"import { Row } from "velix"; export const a = Row;"#);

	assert!(contains(&used, "velix/core"));
	assert!(contains(&used, "velix/layout"));
	assert!(!contains(&used, "velix"));
}

/// 補間を利用する経路を残し、名前付き import の順序にかかわらず画面を先に接続する。
#[test]
fn numeric_motion_survives_alias_namespace_and_lazy_imports() {
	for source in [
		r#"import { animate as move } from "velix"; export const play = move;"#,
		r#"import { spring as move, View } from "velix"; export const data = [move, View];"#,
		r#"import * as ui from "velix"; export const play = ui.animate;"#,
		r#"export { spring } from "velix";"#,
		r#"export const api = () => import("velix");"#,
	] {
		let update = compile(source);
		let order = |name| update.modules.iter().position(|m| m.id == name).unwrap();

		assert!(order("velix/core") < order("velix/animation"), "{source}");
		let bundle = update.package(true, true).unwrap();

		assert!(bundle.code.contains("velix/animation"), "{source}");
	}

	let lazy = compile(
		r#"import { Text } from "velix";
		export const label = Text;
		export const play = () => import("velix/animation");"#,
	);
	let bundle = lazy.package(true, true).unwrap();

	assert_eq!(bundle.lazy_modules.unwrap(), ["velix/animation"]);
}

/// 位置の代役や型を使うだけのアプリでは、測位や許可照会の実装を含めない。
#[test]
fn location_only_follows_real_imports() {
	for source in [
		r#"import type { Position } from "velix/device"; export const x: Position | null = null;"#,
		r#"import { createLocationMock } from "velix/location-mock";
		   export const x = createLocationMock("denied");"#,
		r#"import { Camera } from "velix/device"; export const x = Camera;"#,
	] {
		let update = compile(source);

		assert!(!contains(&update, "velix/location"));
		assert!(!contains(&update, "velix/location-web"));
		assert!(!update.bundle().unwrap().contains("watchPosition"));
		assert!(!update.package(true, true).unwrap().features.location);
	}

	let real = compile(
		r#"import { Location as Here } from "velix/device";
		   export const x = Here.current;"#,
	);

	assert!(real.package(true, true).unwrap().features.location);
	assert!(contains(&real, "velix/location"));
	assert!(contains(&real, "velix/location-web"));
	assert!(!contains(&real, "velix/camera"));
	assert!(!contains(&real, "velix/location-mock"));
}

/// 素材の形式から、画像の処理の要否を決める。SVG は拡張子、ほかは中身で見分ける。
#[test]
fn asset_formats_select_decoders() {
	let mut update = compile("export const name = 1;");
	let mut add = |id: &str, data: &[u8]| {
		update.assets.push(velix_protocol::Asset {
			id: id.into(),
			data: data.to_vec(),
		});
	};

	add("icon.SVG", b"<svg/>");
	add("photo.png", &[0xff, 0xd8, 0xff, 0xe0]);
	add("move.webp", b"RIFF\0\0\0\0WEBP");
	add("font.ttf", &[0, 1, 0, 0]);
	assert_eq!(
		update.package(true, true).unwrap().features,
		NativeFeatures {
			svg: true,
			jpeg: true,
			webp: true,
			..Default::default()
		}
	);
}

/// `svg` 要素は素材がなくても描くので、タグ名を書いたコードがあれば SVG の処理を含める。
#[test]
fn svg_elements_select_the_vector_reader() {
	let update = compile(r#"export const tag = "svg";"#);

	assert!(update.package(true, true).unwrap().features.svg);
}
