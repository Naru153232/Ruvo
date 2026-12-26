/**
 * ネイティブ同梱版に開発用モジュールや接続設定が残っていないか確かめる。
 * Apple の .app またはテスト用に展開した Android の APK を受け取る。
 */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";

const dir = process.argv[2];
const features = process.argv[3];

if (features && features !== "base") {
	const options = features.split(",");
	const known = ["storage", "files", "haptics", "notifications", "camera", "location", "widgets"];

	assert(options.every((f) => known.includes(f)), features);
	assert.equal(new Set(options).size, options.length);
}

assert(dir, "検査するアプリの場所を指定してください");

const forbidden = [
	"moduleScopes", "developmentModules", "collectStale", "__ruvo/dev.json", "RUVO_TOKEN",
];
let app = false;
let binary = false;

/** テスト用アプリの要求に合わせ、OS の参照と設定ファイル処理の有無を確認する。 */
function checkFeatures(name: string, bytes: Buffer): void {
	if (!features) {
		return;
	}

	const storage = features.includes("storage");
	const files = features.includes("files");
	const haptics = features.includes("haptics");
	const notifications = features.includes("notifications");
	const camera = features.includes("camera");
	const location = features.includes("location");

	if (name === "classes.dex") {
		assert.equal(bytes.includes("ApproximateLocation"), location, "位置の取得処理");
		assert.equal(bytes.includes("Landroid/location/LocationManager;"), location, "測位 API");
		assert.equal(
			bytes.includes("android.permission.ACCESS_COARSE_LOCATION"),
			location,
			"概算の位置",
		);
		assert(!bytes.includes("android.permission.ACCESS_FINE_LOCATION"), "正確な位置は要求しない");
		assert(!bytes.includes("android.permission.ACCESS_BACKGROUND_LOCATION"), "背面で測位しない");
		assert.equal(bytes.includes("CameraCapture"), camera, "Android の撮影処理");
		assert.equal(bytes.includes("android.media.action.IMAGE_CAPTURE"), camera, "標準カメラの呼び出し");
		assert(!bytes.includes("android.permission.CAMERA"), "端末の撮影権限は不要");
		assert.equal(bytes.includes("LocalNotifications"), notifications, "Android の通知の実装クラス");
		assert.equal(bytes.includes("ruvo.local"), notifications, "Android の通知チャンネル");
		assert.equal(
			bytes.includes("Landroid/app/NotificationManager;"),
			notifications,
			"Android の通知 API",
		);
		assert.equal(
			bytes.includes("android.permission.POST_NOTIFICATIONS"),
			notifications,
			"通知の権限",
		);
		assert.equal(bytes.includes("performHapticFeedback"), haptics, "Android の触覚 API");
		assert.equal(bytes.includes("Landroid/os/Vibrator;"), haptics, "Android の触覚対応の確認");
		assert.equal(bytes.includes("getFilesDir"), storage || files, "Android の保存先の取得");
	}

	if (["ruvo-shell-macos", "ruvo-shell-ios"].includes(name)) {
		assert.equal(bytes.includes("currentNotificationCenter"), notifications, name + " の通知 API");
	}

	if (name === "ruvo-shell-macos") {
		assert.equal(bytes.includes("AVFoundation.framework"), camera, "macOS の撮影処理");
	}

	if (name === "ruvo-shell-ios") {
		assert.equal(bytes.includes("CoreHaptics.framework"), haptics, "iOS の触覚 API");
		assert.equal(bytes.includes("imagePickerControllerDidCancel:"), camera, "iOS の撮影処理");
	}

	if (["ruvo-shell-macos", "ruvo-shell-ios", "libruvo_shell_android.so"].includes(name)) {
		assert.equal(bytes.includes("settings-v1.json"), storage, name + " の設定ファイル");
		assert.equal(bytes.includes("files-v1"), files, name + " のテキストファイル");
	}
}

/** バイナリを文字列に変換せず、既知の開発時の識別子が混入した場合に失敗する。 */
function inspect(directory: string): void {
	for (const item of readdirSync(directory, { withFileTypes: true })) {
		const file = join(directory, item.name);

		if (item.isDirectory()) {
			inspect(file);
			continue;
		}

		assert(item.isFile(), file);

		const developmentFiles = ["settings.js", "dev.json", "development.js", "scope.js"];

		assert(!developmentFiles.includes(item.name), file);

		const bytes = readFileSync(file);

		checkFeatures(item.name, bytes);

		for (const text of forbidden) {
			assert(!bytes.includes(text), file + " に " + text + " が残っています");
		}

		if (item.name === "application.js") {
			assert(bytes.includes("installPackage"), file);
			// SDK のブートストラップはスタックの関数名として "eval" の語を含むので、呼び出しだけを調べる。
			assert.doesNotMatch(bytes.toString("utf8"), /\bWebSocket\b|\beval\s*\(/, file);
			app = true;
		}

		const hosts = ["ruvo-shell-macos", "ruvo-shell-ios", "libruvo_shell_android.so"];

		if (hosts.includes(item.name)) {
			assert(bytes.length > 0, file);
			binary = true;
		}
	}
}

inspect(dir);
assert(app && binary, "アプリの JS またはホストを確認できません");
console.log("ネイティブ同梱版の JS と開発用識別子を検査しました");
