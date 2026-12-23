//! Pins the JSON on the wire. The CLI and the engine may be built at different
//! times (the engine is cached), so a change here is a protocol change.

use serde_json::json;
use velix_protocol::{
    EngineError, EngineMessage, Module, PROTOCOL_VERSION, ServerMessage, Style, Update,
};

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

#[test]
fn update_is_flat_and_omits_a_missing_map() {
    let message = ServerMessage::Update(Update {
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
            "removed": ["src/old.ts"],
        })
    );
}

#[test]
fn update_lists_default_to_empty() {
    let message = ServerMessage::from_json(r#"{"type":"update","rev":1,"entry":"a.js"}"#).unwrap();
    let ServerMessage::Update(update) = message;
    assert!(update.modules.is_empty() && update.styles.is_empty() && update.removed.is_empty());
}

#[test]
fn unknown_fields_are_ignored() {
    let json = r#"{"type":"applied","rev":1,"ms":2.0,"later":true}"#;
    assert_eq!(
        EngineMessage::from_json(json).unwrap(),
        EngineMessage::Applied { rev: 1, ms: 2.0 }
    );
}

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
