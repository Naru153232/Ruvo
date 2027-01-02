/**
 * macOS、Windows、Linux のホストが OS のメモリ不足を Engine に渡し、監視を終了時に止めるかを、
 * 各実装のソースで確かめる。
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));

/** リポジトリのファイルを読む。 */
function read(path: string): string {
	return readFileSync(root + path, "utf8");
}

const macos = "crates/ruvo-shell-macos/src/macos/";
const windows = "crates/ruvo-shell-windows/src/win32/";
const linux = "crates/ruvo-shell-linux/src/linux/";

// それぞれの OS の仕組みを使うこと。
assert.match(read(`${macos}pressure.rs`), /_dispatch_source_type_memorypressure/);
assert.match(read(`${windows}pressure.rs`), /LowMemoryResourceNotification/);
assert.match(read(`${linux}pressure.rs`), /\/proc\/pressure\/memory/);
assert.match(read(`${linux}pressure.rs`), /MemAvailable:/);

// 知らせが Engine まで届くこと。
assert.match(read(`${macos}host.rs`), /Event::MemoryWarning/);
assert.match(read("crates/ruvo-desktop/src/host.rs"), /Event::MemoryWarning/);
assert.match(read(`${windows}window.rs`), /WM_MEMORY =>[\s\S]*?Host::release_memory/);
assert.match(read(`${linux}app.rs`), /Signal::MemoryWarning =>[\s\S]*?Host::release_memory/);

// 終了時に監視を止めること。
assert.match(read(`${macos}startup.rs`), /ivars\.pressure\.take\(\)/);
assert.match(read(`${windows}requests.rs`), /self\.pressure\.take\(\)/);
assert.match(read(`${linux}mod.rs`), /let _pressure = pressure::watch/);

console.log("desktop memory warning: ok");
