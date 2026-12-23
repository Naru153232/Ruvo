use serde::{Deserialize, Serialize};
use std::fmt;
use velix_protocol::{Module, Style, Update};

/// The `update` message of velix-protocol without `rev`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateSet {
    pub entry: String,
    pub modules: Vec<Module>,
    pub styles: Vec<Style>,
    pub removed: Vec<String>,
}

impl UpdateSet {
    /// True when there is nothing to send to the engine.
    pub fn is_empty(&self) -> bool {
        self.modules.is_empty() && self.styles.is_empty() && self.removed.is_empty()
    }

    pub fn into_update(self, rev: u64) -> Update {
        Update {
            rev,
            entry: self.entry,
            modules: self.modules,
            styles: self.styles,
            removed: self.removed,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Project-root-relative POSIX path.
    pub file: String,
    pub message: String,
    /// 1-based.
    pub line: Option<u32>,
    /// 1-based, counted in characters.
    pub column: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostics(pub Vec<Diagnostic>);

impl fmt::Display for Diagnostics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, d) in self.0.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{}", d.file)?;
            if let (Some(l), Some(c)) = (d.line, d.column) {
                write!(f, ":{l}:{c}")?;
            }
            write!(f, ": {}", d.message)?;
        }
        Ok(())
    }
}

impl std::error::Error for Diagnostics {}
