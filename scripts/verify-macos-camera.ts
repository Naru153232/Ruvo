/**
 * macOS の同梱版で、撮影を使うアプリだけにカメラの処理と利用目的の文が入ることを確かめる。
 * macOS で、ビルド済みの CLI を引数に渡して実行する。カメラは開かない。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/velix");

assert.equal(process.platform, "darwin", "macOS で実行してください");

const work = mkdtempSync(join(tmpdir(), "velix-macos-camera-"));
const app = join(work, "app");

/** CLI と OS のコマンドに、パスを別々の引数で渡す。 */
function run(executable: string, ...args: string[]): string {
	return execFileSync(executable, args, { encoding: "utf8", timeout: 1200000 });
}

/** 同梱版を作り、Info.plist と実行ファイルに撮影の処理が残るかを調べる。 */
function verify(name: string, expected: boolean): void {
	const info = JSON.parse(run(cli, "inspect", "--root", app, "--json"));

	assert.equal(info.nativeFeatures.camera, expected, name + " の機能の判定");
	run(cli, "build", "macos", "--optimize", "size", "--root", app);

	const bundle = join(app, "dist/macos/Velix.app");
	const plist = run("plutil", "-convert", "json", "-o", "-", join(bundle, "Contents/Info.plist"));
	const settings = JSON.parse(plist);

	assert.equal("NSCameraUsageDescription" in settings, expected, name + " の利用目的の文");
	run("codesign", "--verify", "--strict", bundle);

	const binary = readFileSync(join(bundle, "Contents/MacOS/velix-shell-macos"));

	assert.equal(binary.includes("AVFoundation.framework"), expected, name + " の AVFoundation");
	assert.equal(binary.includes("captureOutput:didFinishProcessingPhoto:error:"), expected,
		name + " の写真の受け取り");
	run(process.execPath, "--experimental-strip-types", "scripts/verify-runtime.ts", bundle);
	console.log("macOS の撮影の同梱判定に成功しました", name);
}

try {
	run(cli, "create", app);
	verify("unused", false);
	cpSync("examples/camera/src", join(app, "src"), { recursive: true });
	verify("camera", true);
	writeFileSync(join(app, "src/App.tsx"), `/** 撮影の代役だけを使う。 */
import { Text } from "velix";
import { createCameraMock } from "velix/camera-mock";
const fixture = createCameraMock("cancelled");
/** 実際のカメラを使わない。 */
export default function App() {
	return <Text>{fixture.isAvailable() ? "代役" : "非対応"}</Text>;
}
`);
	verify("mock", false);
} finally {
	rmSync(work, { recursive: true, force: true });
}
