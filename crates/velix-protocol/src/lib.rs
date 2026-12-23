//! Messages exchanged between `velix dev` (the server) and running engines.
//!
//! Browsers and phones cannot listen for connections, so the CLI runs the
//! WebSocket server and every engine connects to it as a client. Several
//! engines may be connected at once. Every message is one text frame holding a
//! JSON object, told apart by its `type` field.
//!
//! 1. The shell learns the server's address and token at startup. On desktop
//!    they come from [`DEV_URL_ENV`] and [`TOKEN_ENV`].
//! 2. The engine connects and sends [`EngineMessage::Hello`]. The server closes
//!    the connection if the token or the protocol version does not match.
//! 3. The server sends [`ServerMessage::Update`]: everything right after each
//!    (re)connection, only what changed afterwards. The engine answers each one
//!    with [`EngineMessage::Applied`] or [`EngineMessage::Error`].
//!
//! An error without a `rev` was not caused by an update, for example an
//! exception thrown by an event handler.

use serde::{Deserialize, Serialize};

/// Version sent in `hello`. Bump it on any incompatible change.
pub const PROTOCOL_VERSION: u32 = 1;

/// WebSocket URL of the dev server, for shells started as a desktop process.
pub const DEV_URL_ENV: &str = "VELIX_DEV_URL";

/// Token of the dev server, for shells started as a desktop process.
pub const TOKEN_ENV: &str = "VELIX_TOKEN";

/// Messages sent by the CLI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ServerMessage {
    Update(Update),
}

/// A set of changed files. Ids are POSIX paths relative to the project root.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Update {
    /// Increases with every update, and comes back in the engine's answer.
    pub rev: u64,
    /// Id of the module that starts the app.
    pub entry: String,
    #[serde(default)]
    pub modules: Vec<Module>,
    #[serde(default)]
    pub styles: Vec<Style>,
    /// Ids of modules and styles that no longer exist.
    #[serde(default)]
    pub removed: Vec<String>,
}

/// A transformed ES module, whose relative imports are already resolved to ids.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Module {
    pub id: String,
    pub code: String,
    /// Source map (version 3) as a JSON string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub id: String,
    pub css: String,
}

/// Messages sent by the engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum EngineMessage {
    Hello {
        protocol: u32,
        token: String,
        /// Name used by `velix dev <platform>`, such as `macos` or `ios`.
        platform: String,
    },
    Applied {
        rev: u64,
        ms: f64,
    },
    Error(EngineError),
}

/// Something went wrong in the engine. Lines and columns start at 1 and, when
/// the module came with a source map, refer to the original source.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EngineError {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rev: Option<u64>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
}

impl ServerMessage {
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("messages always serialize")
    }
}

impl EngineMessage {
    pub fn hello(token: impl Into<String>, platform: impl Into<String>) -> Self {
        Self::Hello {
            protocol: PROTOCOL_VERSION,
            token: token.into(),
            platform: platform.into(),
        }
    }

    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("messages always serialize")
    }
}

impl EngineError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }
}
