//! Turns a Velix project into the modules and styles the engine runs, and
//! afterwards only into what a set of file changes made different.
//!
//! ```no_run
//! # use velix_compiler::Compiler;
//! let mut compiler = Compiler::new("my-app", "src/main.tsx");
//! let everything = compiler.build_all()?;
//! let changes = compiler.apply_changes(&["src/App.tsx".into()])?;
//! # Ok::<(), velix_compiler::Diagnostics>(())
//! ```

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

mod diagnostics;
mod resolve;
mod script;
mod sdk;
mod style;
mod types;

pub use types::*;
pub use velix_protocol::{Module, Style};

/// Everything the engine should currently have, in evaluation order.
#[derive(Default)]
struct State {
    modules: Vec<Module>,
    styles: Vec<Style>,
}

pub struct Compiler {
    root: PathBuf,
    entry: String,
    scripts: HashMap<String, script::Script>,
    styles: HashMap<String, String>,
    sdk: Vec<Module>,
    /// What the last successful call reported.
    sent: Option<State>,
}

impl Compiler {
    /// `root` is the project directory and `entry` the module that starts the
    /// app, relative to it.
    pub fn new(root: impl AsRef<Path>, entry: &str) -> Self {
        let root = root.as_ref();
        Compiler {
            root: root.canonicalize().unwrap_or_else(|_| root.to_path_buf()),
            entry: entry.trim_start_matches("./").to_string(),
            scripts: HashMap::new(),
            styles: HashMap::new(),
            sdk: sdk::modules(),
            sent: None,
        }
    }

    /// Compiles the whole project from scratch and returns all of it.
    pub fn build_all(&mut self) -> Result<UpdateSet, Diagnostics> {
        self.scripts.clear();
        self.styles.clear();
        let state = self.collect()?;
        self.sent = Some(state);
        Ok(self.snapshot().expect("just stored"))
    }

    /// Recompiles what `paths` (absolute, or relative to the root) affect and
    /// returns only what is different from the last successful result.
    ///
    /// On an error nothing is considered sent: the next successful call
    /// includes these changes too.
    pub fn apply_changes(&mut self, paths: &[PathBuf]) -> Result<UpdateSet, Diagnostics> {
        for id in paths.iter().filter_map(|p| resolve::id_of(&self.root, p)) {
            // A path may be a directory that was renamed or removed.
            let inside = format!("{id}/");
            let stale = |key: &String| id.is_empty() || *key == id || key.starts_with(&inside);
            self.scripts.retain(|key, _| !stale(key));
            self.styles.retain(|key, _| !stale(key));
        }

        let state = self.collect()?;
        let before = self.sent.take().unwrap_or_default();
        let old_modules: HashMap<&str, &Module> =
            before.modules.iter().map(|m| (m.id.as_str(), m)).collect();
        let old_styles: HashMap<&str, &Style> =
            before.styles.iter().map(|s| (s.id.as_str(), s)).collect();
        let alive: HashSet<&str> = (state.modules.iter().map(|m| m.id.as_str()))
            .chain(state.styles.iter().map(|s| s.id.as_str()))
            .collect();

        let update = UpdateSet {
            entry: self.entry.clone(),
            // The map alone changing (say, an edited comment) is not worth a reload.
            modules: (state.modules.iter())
                .filter(|m| {
                    old_modules
                        .get(m.id.as_str())
                        .is_none_or(|old| old.code != m.code)
                })
                .cloned()
                .collect(),
            styles: (state.styles.iter())
                .filter(|s| old_styles.get(s.id.as_str()) != Some(s))
                .cloned()
                .collect(),
            removed: (before.modules.iter().map(|m| &m.id))
                .chain(before.styles.iter().map(|s| &s.id))
                .filter(|id| !alive.contains(id.as_str()))
                .cloned()
                .collect(),
        };
        self.sent = Some(state);
        Ok(update)
    }

    /// All of the last successful result, for an engine that (re)connects.
    pub fn snapshot(&self) -> Option<UpdateSet> {
        self.sent.as_ref().map(|state| UpdateSet {
            entry: self.entry.clone(),
            modules: state.modules.clone(),
            styles: state.styles.clone(),
            removed: Vec::new(),
        })
    }

    /// Walks the import graph from the entry, compiling what is not cached.
    fn collect(&mut self) -> Result<State, Diagnostics> {
        let mut walk = Walk {
            state: State {
                modules: self.sdk.clone(),
                styles: Vec::new(),
            },
            seen: resolve::SDK_IDS.iter().map(|id| id.to_string()).collect(),
            errors: Vec::new(),
        };
        let entry = self.entry.clone();
        if !resolve::is_script(&entry) {
            walk.errors.push(diagnostics::whole_file(&entry, "エントリには .ts / .tsx / .js / .jsx を指定してください"));
        } else if self.root.join(&entry).is_file() {
            self.visit(&entry, &mut walk);
        } else {
            walk.errors.push(diagnostics::whole_file(
                &entry,
                "the entry file does not exist",
            ));
        }
        // エントリから到達できなくなった依存を次の保存まで保持しない。
        self.scripts.retain(|id, _| walk.seen.contains(id));
        self.styles.retain(|id, _| walk.seen.contains(id));
        if walk.errors.is_empty() {
            Ok(walk.state)
        } else {
            Err(Diagnostics(walk.errors))
        }
    }

    fn visit(&mut self, id: &str, walk: &mut Walk) {
        if !walk.seen.insert(id.to_string()) {
            return;
        }
        if let Err(reason) = resolve::local_file(&self.root, id) {
            self.scripts.remove(id);
            self.styles.remove(id);
            walk.errors.push(diagnostics::whole_file(id, reason));
            return;
        }
        if resolve::is_css(id) {
            match self.style(id) {
                Ok(css) => walk.state.styles.push(Style {
                    id: id.to_string(),
                    css,
                }),
                Err(error) => walk.errors.push(error),
            }
            return;
        }

        // A file that appeared or disappeared can change where an import leads.
        let moved = self.scripts.get(id).is_some_and(|cached| {
            let now = |i: &script::Import| resolve::resolve(&self.root, id, &i.specifier);
            cached
                .imports
                .iter()
                .any(|i| now(i).ok().as_ref() != Some(&i.id))
        });
        if moved {
            self.scripts.remove(id);
        }
        if !self.scripts.contains_key(id) {
            let compiled = read(&self.root, id)
                .map_err(|e| vec![e])
                .and_then(|source| script::compile(&self.root, id, &source));
            match compiled {
                Ok(script) => {
                    self.scripts.insert(id.to_string(), script);
                }
                Err(errors) => return walk.errors.extend(errors),
            }
        }

        let imports: Vec<String> = self.scripts[id]
            .imports
            .iter()
            .map(|i| i.id.clone())
            .collect();
        for import in &imports {
            self.visit(import, walk);
        }
        // After its imports, the order in which modules are evaluated.
        let script = &self.scripts[id];
        walk.state.modules.push(Module {
            id: id.to_string(),
            code: script.code.clone(),
            map: script.map.clone(),
        });
    }

    fn style(&mut self, id: &str) -> Result<String, Diagnostic> {
        if let Some(css) = self.styles.get(id) {
            return Ok(css.clone());
        }
        let css = read(&self.root, id)?;
        style::check(id, &css)?;
        self.styles.insert(id.to_string(), css.clone());
        Ok(css)
    }
}

struct Walk {
    state: State,
    seen: HashSet<String>,
    errors: Vec<Diagnostic>,
}

fn read(root: &Path, id: &str) -> Result<String, Diagnostic> {
    let path = resolve::local_file(root, id).map_err(|reason| diagnostics::whole_file(id, reason))?;
    fs::read_to_string(path)
        .map_err(|e| diagnostics::whole_file(id, format!("cannot read: {e}")))
}
