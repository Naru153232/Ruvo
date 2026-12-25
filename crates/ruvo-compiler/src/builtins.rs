//! npm のパッケージが読む Node.js の組み込みモジュールの代わりを用意する。
//!
//! `events`、`path`、`util` はよく使う範囲を同梱する。ファイル、通信、プロセスなどは
//! アプリから使えないので空のモジュールにする。アプリ自身のコードからの import は、
//! これまでどおり解決できないエラーにする。

use std::path::Path;
use std::sync::OnceLock;

use crate::sdk::Embedded;
use crate::{Diagnostics, Module, script};

/// 中身のないモジュールの id。`package.json` の `browser` が `false` の指定にも使う。
pub(crate) const EMPTY: &str = "ruvo-node:empty";

/// id と埋め込んだソース。
const SOURCES: [(&str, &str); 4] = [
	(EMPTY, include_str!("node/empty.js")),
	("ruvo-node:events", include_str!("node/events.js")),
	("ruvo-node:path", include_str!("node/path.js")),
	("ruvo-node:util", include_str!("node/util.js")),
];

/// 代わりを空にする組み込みモジュール。
const ABSENT: [&str; 28] = [
	"assert",
	"async_hooks",
	"buffer",
	"child_process",
	"cluster",
	"crypto",
	"dgram",
	"dns",
	"fs",
	"http",
	"http2",
	"https",
	"module",
	"net",
	"os",
	"perf_hooks",
	"process",
	"querystring",
	"readline",
	"stream",
	"string_decoder",
	"timers",
	"tls",
	"tty",
	"url",
	"vm",
	"worker_threads",
	"zlib",
];

/// このモジュールが用意する id か。
pub(crate) fn is_builtin(id: &str) -> bool {
	SOURCES.iter().any(|(known, _)| *known == id)
}

/// Node.js の組み込みモジュールの名前なら、代わりの id を返す。`fs/promises` の形も対象。
pub(crate) fn substitute(specifier: &str) -> Option<&'static str> {
	let name = specifier.strip_prefix("node:").unwrap_or(specifier);
	let base = name.split_once('/').map_or(name, |(base, _)| base);

	match name {
		"events" => Some("ruvo-node:events"),
		"path" | "path/posix" => Some("ruvo-node:path"),
		"util" => Some("ruvo-node:util"),
		_ => ABSENT.contains(&base).then_some(EMPTY),
	}
}

/// 変換済みの代わりのモジュールを返す。
pub(crate) fn lookup(id: &str) -> Option<Result<&'static Embedded, &'static Diagnostics>> {
	static CACHE: [OnceLock<Result<Embedded, Diagnostics>>; SOURCES.len()] =
		[const { OnceLock::new() }; SOURCES.len()];
	let index = SOURCES.iter().position(|(known, _)| *known == id)?;
	let (id, source) = SOURCES[index];
	let result = CACHE[index].get_or_init(|| {
		let compiled = script::compile(Path::new(""), "builtin.js", source).map_err(Diagnostics)?;

		Ok(Embedded {
			module: Module {
				id: id.to_string(),
				code: compiled.code,
				map: None,
			},
			imports: compiled.imports,
		})
	});

	Some(result.as_ref())
}
