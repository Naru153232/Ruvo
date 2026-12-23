//! Engine が持つ内容と、前回送った内容との差分。

use std::collections::{HashMap, HashSet};

use velix_protocol::{Asset, Module, Style};

use crate::UpdateSet;

/// Engine が持つべき全内容。評価順に並ぶ。
#[derive(Default)]
pub(crate) struct State {
	/// CLI 専用。更新プロトコルや配布ファイルに載せない。
	pub ui: crate::UiReport,
	/// SDK のうち import が到達したものだけを参照する。
	pub sdk: Vec<&'static Module>,
	pub modules: Vec<Module>,
	pub styles: Vec<Style>,
	pub assets: Vec<Asset>,
}

impl State {
	/// SDK を先に渡す。保存時は参照を比較し、送信するモジュールだけをコピーする。
	pub fn all_modules(&self) -> impl Iterator<Item = &Module> {
		self.sdk.iter().copied().chain(&self.modules)
	}
}

/// `before` を持つ Engine を `state` にする更新。
pub(crate) fn between(entry: &str, before: &State, state: &State) -> UpdateSet {
	let old_modules: HashMap<&str, &Module> =
		before.all_modules().map(|m| (m.id.as_str(), m)).collect();
	let alive: HashSet<&str> = (state.all_modules().map(|m| m.id.as_str()))
		.chain(state.styles.iter().map(|s| s.id.as_str()))
		.chain(state.assets.iter().map(|a| a.id.as_str()))
		.collect();

	// CSS Modules は同じ id がモジュールとスタイルの両方にある。
	let mut gone = HashSet::new();

	UpdateSet {
		entry: entry.to_string(),
		// ソースマップだけの変化(コメントの編集など)では再読み込みしない。
		modules: state
			.all_modules()
			.filter(|m| {
				old_modules
					.get(m.id.as_str())
					.is_none_or(|old| !std::ptr::eq(*old, *m) && old.code != m.code)
			})
			.cloned()
			.collect(),
		styles: changed_styles(&before.styles, &state.styles),
		assets: changed_assets(&before.assets, &state.assets),
		removed: (before.all_modules().map(|m| &m.id))
			.chain(before.styles.iter().map(|s| &s.id))
			.chain(before.assets.iter().map(|a| &a.id))
			.filter(|id| !alive.contains(id.as_str()) && gone.insert(id.as_str()))
			.cloned()
			.collect(),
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

/// 新しい asset と、中身が変わった asset。
fn changed_assets(before: &[Asset], now: &[Asset]) -> Vec<Asset> {
	let old: HashMap<&str, &Asset> = before.iter().map(|a| (a.id.as_str(), a)).collect();

	now.iter()
		.filter(|asset| old.get(asset.id.as_str()) != Some(asset))
		.cloned()
		.collect()
}
