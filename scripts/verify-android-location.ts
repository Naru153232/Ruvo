// アプリの設定とソースを独立に変え、実際の APK の権限と DEX に測位が残る条件を検査する。
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const tools = process.argv[3];

assert(tools, "Android SDK の Build-Tools ディレクトリを指定してください");

const work = mkdtempSync(join(tmpdir(), "velix-position-"));
const app = join(work, "app");

/** CLI と Android SDK にパスを別々の引数で渡す。 */
function run(executable: string, ...args: string[]): string {
	return execFileSync(executable, args, { encoding: "utf8", timeout: 600000 });
}

/** 明示的な指定と使用の両方がそろった場合だけ概算の位置を許可する。 */
function verify(name: string, optedIn: boolean, expected: boolean): void {
	const setting = optedIn ? ', permissions: {location: "approximate"}' : "";

	writeFileSync(join(app, "velix.config.ts"),
		'/** 権限の選択だけを確認する一時アプリ。 */\n' +
		'export default { appId: "dev.velix.verify.position"' + setting + ' };\n');

	const info = JSON.parse(run(cli, "inspect", "--root", app, "--json"));

	assert.equal(info.nativeFeatures.location, expected);
	run(cli, "build", "android", "--optimize", "size", "--root", app);

	const apk = join(app, "dist/android/Velix.apk");

	run(join(tools, "apksigner"), "verify", apk);
	run(join(tools, "zipalign"), "-c", "-P", "16", "4", apk);

	const manifest = run(join(tools, "aapt2"), "dump", "permissions", apk);
	const entries = manifest.split("\n").filter((line) => line.startsWith("uses-permission"));

	assert.deepEqual(entries, expected
		? ["uses-permission: name='android.permission.ACCESS_COARSE_LOCATION'"] : []);

	const dest = join(work, name);

	run("unzip", "-q", apk, "assets/*", "lib/*", "classes.dex", "-d", dest);

	const feature = expected ? "location" : "base";

	run(process.execPath, "--experimental-strip-types", "scripts/verify-runtime.ts", dest, feature);
	console.log("位置権限と DEX の検査に成功しました", name, info.bundleBytes);
}

try {
	run(cli, "create", app);
	verify("unused", true, false);
	cpSync("examples/location/src", join(app, "src"), { recursive: true });
	verify("without-setting", false, false);
	verify("enabled", true, true);
	writeFileSync(join(app, "src/App.tsx"), `/** 位置の代役だけを使う。 */
import { Text } from "velix";
import { createLocationMock } from "velix/location-mock";
const fixture = createLocationMock("denied");
/** 実際の許可状態を読み込まない。 */
export default function App() {
	return <Text>{fixture.isAvailable() ? "代役" : "非対応"}</Text>;
}
`);
	verify("mock", true, false);
} finally {
	rmSync(work, { recursive: true, force: true });
}
