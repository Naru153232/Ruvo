// ruvo/contacts と ruvo/calendar を使う APK にだけ、権限が入ることを検査する。端末の連絡先と予定には触れない。
// 実行例: node --experimental-strip-types scripts/verify-android-contacts-calendar.ts target/release/ruvo <Build-Tools>
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const tools = process.argv[3];

assert(tools, "Android SDK の Build-Tools ディレクトリを指定してください");

const work = mkdtempSync(join(tmpdir(), "ruvo-contacts-"));
const app = join(work, "app");

/** CLI と Android SDK にパスを別々の引数で渡す。 */
function run(executable: string, ...args: string[]): string {
	return execFileSync(executable, args, { encoding: "utf8", timeout: 600000 });
}

/** APK を作り、権限の有無を確かめる。 */
function verify(expected: boolean): void {
	run(cli, "build", "android", "--optimize", "size", "--root", app);

	const apk = join(app, "dist/android/Ruvo.apk");
	const manifest = run(join(tools, "aapt2"), "dump", "xmltree", "--file", "AndroidManifest.xml", apk);

	for (const name of ["READ_CONTACTS", "WRITE_CONTACTS", "READ_CALENDAR", "WRITE_CALENDAR"]) {
		assert.equal(manifest.includes(`android.permission.${name}`), expected);
	}
}

try {
	run(cli, "init", app);
	verify(false);
	writeFileSync(join(app, "src/App.tsx"), `/** 使えるかを表示するだけ。 */
import { Text } from "ruvo";
import { Calendar } from "ruvo/calendar";
import { Contacts } from "ruvo/contacts";

/** 使えるかを表示する。 */
export default function App() {
	return <Text>{Contacts.isAvailable() && Calendar.isAvailable() ? "対応" : "非対応"}</Text>;
}
`);
	verify(true);
} finally {
	rmSync(work, { recursive: true, force: true });
}
