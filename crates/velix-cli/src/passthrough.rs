//! velix-compiler が入るまでの代役。TS/TSX の変換はせず、ファイルをそのまま送る。

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use velix_protocol::{Module, Style, Update};

use crate::compile::Compile;

pub struct Passthrough {
    root: PathBuf,
    entry: String,
}

impl Passthrough {
    pub fn new(root: &Path, entry: &str) -> Self {
        Self {
            root: root.to_path_buf(),
            entry: entry.to_string(),
        }
    }

    fn add(&self, path: &Path, update: &mut Update) -> Result<()> {
        let id = path
            .strip_prefix(&self.root)?
            .to_string_lossy()
            .replace('\\', "/");
        if !path.exists() {
            update.removed.push(id);
            return Ok(());
        }
        if path.is_dir() {
            return Ok(());
        }
        let text = fs::read_to_string(path).with_context(|| format!("{id} を読めません"))?;
        if id.ends_with(".css") {
            update.styles.push(Style { id, css: text });
        } else {
            update.modules.push(Module {
                id,
                code: text,
                map: None,
            });
        }
        Ok(())
    }

    fn walk(&self, dir: &Path, update: &mut Update) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if !crate::watch::is_source(&self.root, &path) && !path.is_dir() {
                continue;
            }
            if path.is_dir() {
                if crate::watch::is_source_dir(&path) {
                    self.walk(&path, update)?;
                }
            } else {
                self.add(&path, update)?;
            }
        }
        Ok(())
    }

    fn empty(&self) -> Update {
        Update {
            entry: self.entry.clone(),
            ..Update::default()
        }
    }
}

impl Compile for Passthrough {
    fn build_all(&mut self) -> Result<Update> {
        let mut update = self.empty();
        self.walk(&self.root, &mut update)?;
        anyhow::ensure!(
            update.modules.iter().any(|m| m.id == self.entry),
            "{} がありません。--entry で指定してください",
            self.entry
        );
        Ok(update)
    }

    fn apply_changes(&mut self, paths: &[PathBuf]) -> Result<Update> {
        let mut update = self.empty();
        for path in paths {
            self.add(path, &mut update)?;
        }
        Ok(update)
    }
}
