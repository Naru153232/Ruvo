//! 通信のJSONの形を固定する。CLIとEngineは別々にビルドされる(Engineはキャッシュされる)ため、
//! ここが変わる変更はプロトコルの変更にあたる。

use ruvo_protocol::{
	Asset, EngineError, EngineMessage, Module, PROTOCOL_VERSION, Resources, ServerMessage, Style,
	Update,
};
use serde_json::json;

/// 接続開始の形を確認する。
#[test]
fn hello_carries_protocol_token_and_platform() {
	let message = EngineMessage::hello("secret", "macos");
	let value = json!({
		"type": "hello", "protocol": PROTOCOL_VERSION, "token": "secret", "platform": "macos",
	});

	assert_eq!(serde_json::to_value(&message).unwrap(), value);
	assert_eq!(
		EngineMessage::from_json(&value.to_string()).unwrap(),
		message
	);
}

/// 更新の形と、ソースマップの省略を確認する。
#[test]
fn update_is_flat_and_omits_a_missing_map() {
	let message = ServerMessage::Update(Update {
		allow_http: false,
		reset_state: false,
		full_assets: false,
		rev: 3,
		entry: "src/main.tsx".into(),
		modules: vec![Module {
			id: "src/main.tsx".into(),
			code: "export {}".into(),
			map: None,
		}],
		styles: vec![Style {
			id: "src/app.css".into(),
			css: ".a{}".into(),
		}],
		assets: vec![Asset {
			id: "src/logo.png".into(),
			data: vec![0, 255, 16, 7],
		}],
		removed: vec!["src/old.ts".into()],
	});

	assert_eq!(
		serde_json::to_value(&message).unwrap(),
		json!({
			"type": "update",
			"rev": 3,
			"entry": "src/main.tsx",
			"modules": [{"id": "src/main.tsx", "code": "export {}"}],
			"styles": [{"id": "src/app.css", "css": ".a{}"}],
			"assets": [{"id": "src/logo.png", "data": "AP8QBw=="}],
			"removed": ["src/old.ts"],
		})
	);
	assert_eq!(
		ServerMessage::from_json(&message.to_json()).unwrap(),
		message
	);
}

/// 省略した一覧が空になることを確認する。
#[test]
fn update_lists_default_to_empty() {
	let message = ServerMessage::from_json(r#"{"type":"update","rev":1,"entry":"a.js"}"#).unwrap();
	let ServerMessage::Update(update) = message else {
		panic!("更新が必要です")
	};

	assert!(update.modules.is_empty() && update.styles.is_empty() && update.removed.is_empty());
	assert!(update.assets.is_empty());
	assert!(!update.full_assets);
}

/// 素材がすべてなくなった場合も、全件送信の印を伝える。
#[test]
fn full_update_can_remove_every_asset() {
	let message = ServerMessage::Update(Update {
		full_assets: true,
		..Update::default()
	});

	assert_eq!(
		ServerMessage::from_json(&message.to_json()).unwrap(),
		message
	);
}

/// 壊れたアセットを、空として扱わずに断ることを確認する。
#[test]
fn broken_asset_data_is_rejected() {
	let json = r#"{"type":"update","rev":1,"entry":"a.js","assets":[{"id":"a.png","data":"?"}]}"#;

	assert!(ServerMessage::from_json(json).is_err());
}

/// 知らない項目を無視することを確認する。
#[test]
fn unknown_fields_are_ignored() {
	let json = r#"{"type":"applied","rev":1,"ms":2.0,"later":true}"#;

	assert_eq!(
		EngineMessage::from_json(json).unwrap(),
		EngineMessage::Applied { rev: 1, ms: 2.0 }
	);
}

/// Engineの返事の形を確認する。
#[test]
fn engine_messages_have_the_documented_shape() {
	let applied = EngineMessage::Applied { rev: 2, ms: 1.5 };

	assert_eq!(
		serde_json::to_value(&applied).unwrap(),
		json!({"type": "applied", "rev": 2, "ms": 1.5})
	);
	let bare = EngineMessage::Error(EngineError::new("boom"));

	assert_eq!(
		serde_json::to_value(&bare).unwrap(),
		json!({"type": "error", "message": "boom"})
	);
	let located = EngineMessage::Error(EngineError {
		rev: Some(2),
		message: "boom".into(),
		module: Some("a.tsx".into()),
		line: Some(4),
		column: Some(7),
		..EngineError::default()
	});
	let value = json!({
		"type": "error", "rev": 2, "message": "boom",
		"module": "a.tsx", "line": 4, "column": 7,
	});

	assert_eq!(serde_json::to_value(&located).unwrap(), value);
	assert_eq!(
		EngineMessage::from_json(&value.to_string()).unwrap(),
		located
	);
}

/// 表示済みの通知で診断が消えず、次の成功でだけ消える。
#[test]
fn update_diagnostic_preserves_source_location() {
	let error = EngineMessage::Error(EngineError {
		rev: Some(2),
		module: Some("src/App.tsx".into()),
		line: Some(3),
		column: Some(5),
		message: "式を確認してください".into(),
		..EngineError::default()
	});

	assert_eq!(
		error.update_result(),
		Some(Err("src/App.tsx:3:5\n式を確認してください".into()))
	);
	assert_eq!(EngineMessage::Presented { rev: 1 }.update_result(), None);
	assert_eq!(
		EngineMessage::Applied { rev: 3, ms: 1.0 }.update_result(),
		Some(Ok(()))
	);
}

/// ネイティブの同梱ファイルは、改行を含む素材も同じ中身に戻し、途中で切れたものは拒む。
#[test]
fn packed_resources_keep_raw_assets() {
	let resources = Resources {
		allow_http: false,
		styles: vec![Style {
			id: "a.css".into(),
			css: ".a{}\n.b{}".into(),
		}],
		assets: vec![
			Asset {
				id: "a.png".into(),
				data: vec![0, b'\n', 255, b'{'],
			},
			Asset {
				id: "empty".into(),
				data: Vec::new(),
			},
		],
	};
	let packed = resources.clone().pack().unwrap();

	assert_eq!(Resources::unpack(&packed).unwrap(), resources);
	assert!(Resources::unpack(&packed[..packed.len() - 1]).is_err());
	assert!(Resources::unpack(&[&packed[..], b"x"].concat()).is_err());
	assert!(Resources::unpack(b"{}").is_err());
}
