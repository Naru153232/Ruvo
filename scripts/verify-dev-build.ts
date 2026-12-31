/** 導入と更新で同じ番号を保存することを、Rust と共通の試験データで確かめる。 */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { devVersion, recordBuild } from "./lib/dev-version.ts";

const fixture = new URL("../crates/ruvo-cli/tests/fixtures/dev-version.json", import.meta.url);

test("開発版の番号を読み、次の番号を同じ場所に十進数で保存する", () => {
	const home = mkdtempSync(join(tmpdir(), "ruvo-dev-build-"));
	const file = join(home, "dev-build");
	const cases: [string | null, number][] = JSON.parse(readFileSync(fixture, "utf8"));

	try {
		for (const [previous, expected] of cases) {
			if (previous === null) {
				rmSync(file, { force: true });
			} else {
				writeFileSync(file, previous);
			}

			assert.equal(recordBuild(home), expected, String(previous));
			assert.equal(readFileSync(file, "utf8"), String(expected));
		}
		assert.equal(recordBuild(file), 1, "保存先を作れない場合も導入を続ける");
		writeFileSync(file, "1");
		assert.match(devVersion(process.cwd(), home), /^dev\.2( [a-f0-9]+)?$/);
	} finally {
		rmSync(home, { recursive: true, force: true });
	}
});
