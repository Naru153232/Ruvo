//! 画像に使う URL と、表示・外部アプリに渡すだけの URL を区別する。

use ruvo_compiler::{Compiler, UpdateSet};
use std::fs;

/// 画像素材を同梱するプロジェクトを組み立てる。URL はコードとして扱い通信しない。
fn app(body: &str, http: bool) -> UpdateSet {
	let temp = tempfile::tempdir().unwrap();
	let entry = format!(
		r#"
		import {{Image, ImageBackground, Text, Linking, Image as Picture}} from "ruvo";
		import * as Ruvo from "ruvo";
		import logo from "./logo.svg";
		const local = logo;
		const cdn = "https://example.invalid/content.png";
		const LocalImage = Image;
		const Other = {{ Image: () => <Text/> }};
		export default function App(){{ return {body}; }}
	"#
	);

	fs::write(temp.path().join("entry.tsx"), entry).unwrap();
	fs::write(temp.path().join("logo.svg"), "<svg/>").unwrap();
	Compiler::new(temp.path(), "entry.tsx")
		.with_allow_http(http)
		.build_all()
		.unwrap()
}

/// 配布用の機能が通信と 4 形式の展開でそろい、同梱の SVG が独立していることを確認する。
fn check(set: &UpdateSet, explicit: Option<bool>, expected: bool) {
	let flags = set
		.package_configured(true, true, false, explicit)
		.unwrap()
		.features;

	assert_eq!(
		[flags.network, flags.png, flags.jpeg, flags.gif, flags.webp],
		[expected; 5]
	);
	assert!(flags.svg);
}

/// URL が文字列やリンクとして残っても、画像が同梱素材なら通信は不要。
#[test]
fn labels_and_assets() {
	for input in [
		r#"<Image src={logo}/>"#,
		r#"<Image src={logo} source={cdn}/>"#,
		r#"<Image src={logo} {...{alt:'ok'}}/>"#,
		r#"<Image {...props} src={logo}/>"#,
		r#"<Other.Image src={cdn}/>"#,
		r#"<Image source={{uri:local}}/>"#,
		r#"<Text>https://example.invalid/</Text>"#,
		r#"<Text onPress={() => Linking.openURL(cdn)}>{cdn}</Text>"#,
		r#"<Image src="ruvo-photo:1"/>"#,
		r#"<ImageBackground source={true ? logo : local}/>"#,
	] {
		check(&app(input, false), None, false);
	}
}

/// 動的な組み立て、別名、低水準のタグ、通常の URL をいずれも扱う。
#[test]
fn remote_sources() {
	for input in [
		r#"<Picture src={["https","://example.invalid/cover.png"].join("")}/>"#,
		r#"<image src={cdn}/>"#,
		r#"<ImageBackground source={{uri:cdn}}/>"#,
		r#"<Image src="https://example.invalid/pic"/>"#,
		r#"<Image src={undefined} source={cdn}/>"#,
		r#"<Image src={flag ? logo : undefined} source={cdn}/>"#,
		r#"<LocalImage src={cdn}/>"#,
		r#"<Ruvo.Image src={cdn}/>"#,
		r#"Image({src:cdn})"#,
		r#"<Image {...props}/>"#,
		r#"<Image src={((local) => local)(cdn)}/>"#,
	] {
		check(&app(input, false), None, true);
	}
}

/// HTTP の許可は明示する。画像に限った上書きは他の API に影響しない。
#[test]
fn explicit_selection() {
	let http = r#"<Image src="http://example.invalid/cover.png"/>"#;

	check(&app(http, false), None, false);
	check(&app(http, true), None, true);
	check(&app("<Image src={cdn}/>", false), Some(false), false);
	check(&app("<Text/>", false), Some(true), true);
	let set = app("<Text>{fetch('https://example.invalid/')}</Text>", false);
	let flags = set
		.package_configured(true, true, true, Some(false))
		.unwrap()
		.features;

	assert!(flags.network);
	assert!(!flags.png);
}

/// 外部画像の判定が URL に含まれる単語や圧縮の有無に左右されないことを確かめる。
#[test]
fn tab_icons_and_avatar_select_external_images() {
	for (body, remote) in [
		(
			r#"<BottomTab.Item title="A" icon="https://example.invalid/a.png"/>"#,
			true,
		),
		(
			r#"<BottomTab.Item title="B" icon="https://example.invalid/image.png"/>"#,
			true,
		),
		(
			r#"<Tab.Item title="C" options={{selectedIcon:"https://example.invalid/b.png"}}/>"#,
			true,
		),
		(
			r#"<BottomTabs items={[{icon:"https://example.invalid/c.png"}]}/>"#,
			true,
		),
		(
			r#"<BottomTab.Item title="H" options={{activeIcon:"https://example.invalid/h.png"}}/>"#,
			true,
		),
		(
			r#"<BottomTabs items={[{activeIcon:"https://example.invalid/i.png"}]}/>"#,
			true,
		),
		(
			r#"<Avatar name="D" src="https://example.invalid/d.png"/>"#,
			true,
		),
		(
			r#"<BottomTab.Item title="E" icon="http://example.invalid/a.png"/>"#,
			false,
		),
		(
			r#"<BottomTab.Item title="F" icon="asset:local.png"/>"#,
			false,
		),
		(
			r#"<Other.Item title="G" icon="https://example.invalid/image.png"/>"#,
			false,
		),
	] {
		let root = tempfile::tempdir().unwrap();
		let entry = format!(
			r#"import {{BottomTab, Tab, Avatar}} from "ruvo";
			import {{BottomTabs}} from "ruvo/bottom-tabs";
			const Other = {{ Item: () => null }};
			export default function App(){{ return {body}; }}"#
		);

		fs::write(root.path().join("entry.tsx"), entry).unwrap();
		let set = Compiler::new(root.path(), "entry.tsx").build_all().unwrap();

		for minify in [false, true] {
			let f = set.package(true, minify).unwrap().features;

			assert_eq!(
				[f.network, f.png, f.jpeg, f.gif, f.webp],
				[remote; 5],
				"{body}"
			);
		}

		let explicit = set
			.package_configured(true, false, false, Some(!remote))
			.unwrap();

		assert_eq!(explicit.features.network, !remote);
	}
}
