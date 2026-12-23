//! Velix プロジェクトを Engine が実行するモジュールとスタイルに変換し、
//! 以後はファイル変更で変わった分だけを返す。
//!
//! ```no_run
//! # use velix_compiler::Compiler;
//! let mut compiler = Compiler::new("my-app", "src/App.tsx");
//! let everything = compiler.build_all()?;
//! let changes = compiler.apply_changes(&["src/App.tsx".into()])?;
//! # Ok::<(), velix_compiler::Diagnostics>(())
//! ```

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

mod css_import;
mod css_modules;
mod diagnostics;
mod json;
mod keys;
mod module;
mod package;
mod references;
mod resolve;
mod script;
mod sdk;
mod style;
mod types;

pub use sdk::SDK_SOURCES;
pub use types::*;
pub use velix_protocol::{Module, Style};

/// Engine が持つべき全内容。評価順に並ぶ。
#[derive(Default)]
struct State {
	/// 差分比較や更新時のコピーから除く、全プロジェクト共通のコード。
	sdk: &'static [Module],
	modules: Vec<Module>,
	styles: Vec<Style>,
}

pub struct Compiler {
	root: PathBuf,
	entry: String,
	scripts: HashMap<String, script::Script>,
	styles: HashMap<String, Sheet>,
	/// 最後に成功した呼び出しで返した内容。
	sent: Option<State>,
}

impl Compiler {
	/// `root` はプロジェクトのディレクトリ、`entry` は `root` から見たアプリの開始モジュール。
	pub fn new(root: impl AsRef<Path>, entry: &str) -> Self {
		let root = root.as_ref();
		Compiler {
			root: root.canonicalize().unwrap_or_else(|_| root.to_path_buf()),
			entry: entry.trim_start_matches("./").to_string(),
			scripts: HashMap::new(),
			styles: HashMap::new(),
			sent: None,
		}
	}

	/// プロジェクト全体を最初から変換して全件を返す。
	pub fn build_all(&mut self) -> Result<UpdateSet, Diagnostics> {
		self.scripts.clear();
		self.styles.clear();
		let state = self.collect()?;
		self.sent = Some(state);
		Ok(self.snapshot().expect("just stored"))
	}

	/// `paths`(絶対パスか root 相対)の影響分を再変換し、前回成功時との差だけを返す。
	///
	/// エラーのときは何も送ったことにせず、次に成功した呼び出しに変更が含まれる。
	pub fn apply_changes(&mut self, paths: &[PathBuf]) -> Result<UpdateSet, Diagnostics> {
		if self.sent.is_none() {
			return self.build_all();
		}
		self.invalidate(paths);

		let state = self.collect()?;
		let before = self.sent.take().unwrap_or_default();
		let old_modules: HashMap<&str, &Module> =
			before.modules.iter().map(|m| (m.id.as_str(), m)).collect();
		let alive: HashSet<&str> = (state.modules.iter().map(|m| m.id.as_str()))
			.chain(state.styles.iter().map(|s| s.id.as_str()))
			.collect();

		// CSS Modules は同じ id がモジュールとスタイルの両方にある。
		let mut gone = HashSet::new();
		let update = UpdateSet {
			entry: self.entry.clone(),
			// ソースマップだけの変化(コメントの編集など)では再読み込みしない。
			modules: (state.modules.iter())
				.filter(|m| {
					old_modules
						.get(m.id.as_str())
						.is_none_or(|old| old.code != m.code)
				})
				.cloned()
				.collect(),
			styles: changed_styles(&before.styles, &state.styles),
			removed: (before.modules.iter().map(|m| &m.id))
				.chain(before.styles.iter().map(|s| &s.id))
				.filter(|id| !alive.contains(id.as_str()) && gone.insert(id.as_str()))
				.cloned()
				.collect(),
		};
		self.sent = Some(state);
		Ok(update)
	}

	/// 変更されたパスに当たるキャッシュを捨てる。別名の symlink でも実体で比べる。
	/// パスは名前変更や削除されたディレクトリのこともある。
	fn invalidate(&mut self, paths: &[PathBuf]) {
		let root = &self.root;
		let real = |path: &Path| resolve::real_path(root, path);
		let changed: Vec<PathBuf> = paths.iter().filter_map(|path| real(path)).collect();
		let fresh = |id: &String| {
			let here = real(Path::new(id));
			!here.is_some_and(|here| changed.iter().any(|path| here.starts_with(path)))
		};
		self.scripts.retain(|id, _| fresh(id));
		self.styles.retain(|id, _| fresh(id));
	}

	/// (再)接続した Engine に送る、最後に成功した内容の全件。
	pub fn snapshot(&self) -> Option<UpdateSet> {
		self.sent.as_ref().map(|state| UpdateSet {
			entry: self.entry.clone(),
			modules: state.sdk.iter().chain(&state.modules).cloned().collect(),
			styles: state.styles.clone(),
			removed: Vec::new(),
		})
	}

	/// entry から import をたどり、キャッシュにないものを変換する。
	fn collect(&mut self) -> Result<State, Diagnostics> {
		let mut walk = Walk {
			state: State {
				sdk: sdk::modules()?,
				..State::default()
			},
			seen: SDK_SOURCES
				.iter()
				.map(|(id, _, _)| id.to_string())
				.collect(),
			errors: Vec::new(),
		};
		let entry = self.entry.clone();
		if !resolve::is_script(&entry) {
			walk.errors.push(diagnostics::whole_file(
				&entry,
				"エントリには .ts / .tsx / .js / .jsx を指定してください",
			));
		} else if self.root.join(&entry).is_file() {
			self.visit(&entry, &mut walk);
		} else {
			walk.errors.push(diagnostics::whole_file(
				&entry,
				"the entry file does not exist",
			));
		}
		// 到達できなくなった依存をキャッシュから除く。
		self.scripts.retain(|id, _| walk.seen.contains(id));
		self.styles.retain(|id, _| walk.seen.contains(id));
		if walk.errors.is_empty() {
			Ok(walk.state)
		} else {
			Err(Diagnostics(walk.errors))
		}
	}

	/// id のモジュールと、その import 先を順に集める。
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
				Ok(sheet) => {
					// 参照先を先に並べて、import 元の指定が後に勝つようにする。
					for import in &sheet.imports {
						match css_import::target(&self.root, id, import) {
							Ok(target) => self.visit(&target, walk),
							Err(message) => walk.errors.push(sheet.error(id, import, message)),
						}
					}
					walk.style(id, sheet);
				}
				Err(error) => walk.errors.push(error),
			}
			return;
		}

		// ファイルの追加や削除で、import の解決先が変わることがある。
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
			let entry = id == self.entry;
			let compiled = read(&self.root, id)
				.map_err(|e| vec![e])
				.and_then(|source| script::compile_as(&self.root, id, &source, entry));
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
		// import 先を先に並べる。モジュールが評価される順になる。
		let script = &self.scripts[id];
		walk.state.modules.push(Module {
			id: id.to_string(),
			code: script.code.clone(),
			map: script.map.clone(),
		});
	}

	/// CSS を読み、検査してキャッシュする。
	fn style(&mut self, id: &str) -> Result<Sheet, Diagnostic> {
		if let Some(sheet) = self.styles.get(id) {
			return Ok(sheet.clone());
		}
		let source = read(&self.root, id)?;
		let (css, imports) = css_import::extract(&source);
		style::check(id, &css)?;
		let (css, exports) = if css_modules::is_css_module(id) {
			let (css, exports) = css_modules::scope(id, &css);
			(css, Some(exports))
		} else {
			(css, None)
		};
		let sheet = Sheet {
			css,
			exports,
			source: if imports.is_empty() {
				String::new()
			} else {
				source
			},
			imports,
		};
		self.styles.insert(id.to_string(), sheet.clone());
		Ok(sheet)
	}
}

/// 読み込んだスタイルシート。
#[derive(Clone)]
struct Sheet {
	css: String,
	/// CSS Modules のときの、対応表を公開するコード。
	exports: Option<String>,
	imports: Vec<css_import::CssImport>,
	/// `@import` の位置を診断で示すための元のソース。`@import` がなければ空。
	source: String,
}

impl Sheet {
	/// `@import` を書いた場所を指す診断。
	fn error(&self, id: &str, import: &css_import::CssImport, message: String) -> Diagnostic {
		diagnostics::at(id, &self.source, import.offset, message)
	}
}

struct Walk {
	state: State,
	seen: HashSet<String>,
	errors: Vec<Diagnostic>,
}

impl Walk {
	/// スタイルを加える。CSS Modules なら対応表のモジュールも加える。
	fn style(&mut self, id: &str, sheet: Sheet) {
		let id = id.to_string();
		if let Some(code) = sheet.exports {
			self.state.modules.push(Module {
				id: id.clone(),
				code,
				map: None,
			});
		}
		self.state.styles.push(Style { id, css: sheet.css });
	}
}

/// Engine は空でない styles を全体とみなして置き換える。そのため、外れた分を除いて
/// 内容か順序が変われば全件を返し、変わらなければ空にする。
fn changed_styles(before: &[Style], now: &[Style]) -> Vec<Style> {
	let kept = before
		.iter()
		.filter(|old| now.iter().any(|style| style.id == old.id));
	if kept.eq(now.iter()) {
		Vec::new()
	} else {
		now.to_vec()
	}
}

/// プロジェクト内のファイルを読む。
fn read(root: &Path, id: &str) -> Result<String, Diagnostic> {
	let path =
		resolve::local_file(root, id).map_err(|reason| diagnostics::whole_file(id, reason))?;
	fs::read_to_string(path).map_err(|e| diagnostics::whole_file(id, format!("cannot read: {e}")))
}
