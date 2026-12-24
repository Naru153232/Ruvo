/**
 * アプリの Java と Kotlin を呼ぶ土台 (crates/velix-shell-android/usercode) をコンパイルできるか確かめる。
 * JDK と android.jar が必要。APK は作らず、端末にも触れない。
 *
 * 実行例: node --experimental-strip-types scripts/verify-android-usercode.ts <android.jar の場所>
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const jar = process.argv[2];

if (!jar) {
	throw new Error("android.jar の場所を指定してください");
}

const sources = resolve("crates/velix-shell-android/usercode");
const scratch = mkdtempSync(join(tmpdir(), "velix-usercode-"));

try {
	// CLI が作る一覧の代わりに、空の一覧を使う。
	const table = join(scratch, "NativeTable.java");

	writeFileSync(table, `package dev.velix;
final class NativeTable {
	static final String[][] MODULES = {};
	static final String[][] VIEWS = {};
}
`);

	const files = readdirSync(sources).filter((name) => name.endsWith(".java"));

	execFileSync("javac", [
		"-encoding", "UTF-8", "--release", "11", "-Xlint:-options", "-parameters",
		"-classpath", resolve(jar), "-d", join(scratch, "classes"),
		table, ...files.map((name) => join(sources, name)),
	], { stdio: "inherit" });
	console.log("自作の Java と Kotlin を呼ぶ土台をコンパイルできました");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
