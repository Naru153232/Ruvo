/**
 * ネイティブのカウンターに開発用モジュールや接続設定が残っていないか確かめる。
 * Apple の .app またはテスト用に展開した Android の APK を受け取る。
 */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";

const dir = process.argv[2];
assert(dir, "検査するアプリの場所を指定してください");
const forbidden = ["moduleScopes", "developmentModules", "collectStale", "__velix/dev.json", "VELIX_TOKEN"];
let app = false;
let binary = false;

/** バイナリを文字列に変換せず、既知の開発時の識別子が混入した場合に失敗する。 */
function inspect(directory) {
	for (const item of readdirSync(directory, { withFileTypes: true })) {
		const file = join(directory, item.name);
		if (item.isDirectory()) {
			inspect(file);
			continue;
		}
		assert(item.isFile(), file);
		assert(!["settings.js", "dev.json", "development.js", "scope.js"].includes(item.name), file);
		const bytes = readFileSync(file);
		for (const text of forbidden) assert(!bytes.includes(text), file + " に " + text + " が残っています");
		if (item.name === "application.js") {
			assert(bytes.includes("installPackage"), file);
			assert.doesNotMatch(bytes.toString("utf8"), /\b(?:WebSocket|eval)\b/, file);
			app = true;
		}
		if (["velix-shell-macos", "velix-shell-ios", "libvelix_shell_android.so"].includes(item.name)) {
			assert(bytes.length > 0, file);
			binary = true;
		}
	}
}

inspect(dir);
assert(app && binary, "アプリの JS またはホストを確認できません");
console.log("ネイティブ同梱版の JS と開発用識別子を検査しました");
