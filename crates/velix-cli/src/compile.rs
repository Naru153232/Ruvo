//! コンパイラとの境界と、送る内容の現在の全体像。

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::Result;
use velix_protocol::{Module, Style, Update};

/// `rev` は使わない。
pub trait Compile {
    fn build_all(&mut self) -> Result<Update>;
    fn apply_changes(&mut self, paths: &[PathBuf]) -> Result<Update>;
}

/// 変換結果を積み上げたもの。あとから接続した Engine に全件を送るために持つ。
#[derive(Default)]
pub struct Snapshot {
    entry: String,
    modules: BTreeMap<String, Module>,
    styles: BTreeMap<String, Style>,
}

impl Snapshot {
    pub fn apply(&mut self, update: &Update) {
        self.entry.clone_from(&update.entry);
        for id in &update.removed {
            self.modules.remove(id);
            self.styles.remove(id);
        }
        for m in &update.modules {
            self.modules.insert(m.id.clone(), m.clone());
        }
        for s in &update.styles {
            self.styles.insert(s.id.clone(), s.clone());
        }
    }

    pub fn full(&self, rev: u64) -> Update {
        Update {
            rev,
            entry: self.entry.clone(),
            modules: self.modules.values().cloned().collect(),
            styles: self.styles.values().cloned().collect(),
            removed: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_reflects_all_deltas() {
        let module = |id: &str, code: &str| Module {
            id: id.into(),
            code: code.into(),
            map: None,
        };
        let mut snapshot = Snapshot::default();
        snapshot.apply(&Update {
            entry: "a".into(),
            modules: vec![module("a", "1"), module("b", "1")],
            styles: vec![Style {
                id: "s.css".into(),
                css: "x".into(),
            }],
            ..Update::default()
        });
        snapshot.apply(&Update {
            entry: "a".into(),
            modules: vec![module("a", "2")],
            removed: vec!["b".into(), "s.css".into()],
            ..Update::default()
        });
        let full = snapshot.full(7);
        assert_eq!(full.modules, [module("a", "2")]);
        assert!(full.styles.is_empty() && full.removed.is_empty());
        assert_eq!((full.rev, full.entry.as_str()), (7, "a"));
    }
}
