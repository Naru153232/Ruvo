/**
 * `ruvo update` が依存をすべて更新し、版が変わったものだけを表示することを、npm の代わりで調べる。
 *
 * `node --experimental-strip-types scripts/verify-update-packages.ts <ruvo の本体>`。
 * macOS と Linux 用。通信はしない。
 */
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";

const ruvo = resolve(process.argv[2] ?? "ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-update-packages-"));
const app = join(work, "app");
const bin = join(work, "bin");

/** 失敗したら、内容を付けて止める。 */
function expect(condition: boolean, message: string): void {
	if (!condition) {
		throw new Error(message);
	}
}

/** 入っている依存を作る。 */
function place(name: string, version: string): void {
	const folder = join(app, "node_modules", name);

	mkdirSync(folder, { recursive: true });
	writeFileSync(join(folder, "package.json"), JSON.stringify({ name, version }));
}

/** 版の確認と更新で同じテスト用の保存先とコマンドを使う。 */
function run(args: string[], source: string, success = true): { stdout: string; stderr: string } {
	const result = spawnSync(ruvo, args, {
		cwd: app,
		encoding: "utf8",
		env: {
			...process.env,
			PATH: `${bin}${delimiter}${process.env.PATH}`,
			RUVO_SOURCE: source,
			RUVO_LANG: "en",
			RUVO_NO_UPDATE: "1",
			RUVO_NO_CONSOLIDATE: "1",
			RUVO_HOME: join(work, "home"),
			// 最新版を調べられないようにして、必ず道具の更新を動かす。
			npm_config_registry: "http://127.0.0.1:9/",
		},
	});

	expect(result.status === (success ? 0 : 1), `終了状態が違います\n${result.stdout}${result.stderr}`);
	return result;
}

/** 更新を 1 回実行し、標準出力と標準エラーを返す。 */
function update(source = join(work, "no-source"), success = true): { stdout: string; stderr: string } {
	return run(["update", "--package-manager", "npm"], source, success);
}

/** 依存の解決が成功しても、続くロックの同期が失敗すれば成功表示を出さない。 */
function checkLockFailure(npm: string, source: string, original: string, version: string): void {
	const lock = join(app, "package-lock.json");
	const path = join(app, "package.json");
	const local = join(source, "packages/ruvo/src/index.ts");
	const installed = join(app, "node_modules/ruvo");
	const sdkFile = join(installed, "src/index.ts");
	const originalLock = {
		lockfileVersion: 3,
		packages: {
			"": { dependencies: { ruvo: "0.0.1", kept: "0.0.1" } },
			"node_modules/ruvo": { name: "@ruvodev/core", version: "0.0.1" },
			"node_modules/kept": { version: "0.0.1", license: "MIT" },
		},
	};
	const updated = structuredClone(originalLock);

	updated.packages[""].dependencies.ruvo = "npm:@ruvodev/core@<=" + version;
	writeFileSync(path, original);
	writeFileSync(lock, JSON.stringify(originalLock));
	writeFileSync(local, "// 手元の SDK\n");

	// 依存の解決でロックを更新し、install が SDK を入れ替えたところで失敗する。
	writeFileSync(npm, `#!/bin/sh
case "$1" in
	update)
		[ "$(cat package-lock.json)" = '${JSON.stringify(originalLock)}' ] || exit 15
		printf '%s' '${JSON.stringify(updated)}' > package-lock.json ;;
	install)
		echo '{"version":"0.0.1"}' > node_modules/ruvo/package.json
		echo old > node_modules/ruvo/src/index.ts
		echo lock-failed >&2
		exit 13 ;;
	*) exit 14 ;;
esac
`);
	const result = update(source, false);
	const manifest = JSON.parse(readFileSync(path, "utf8"));
	const placed = JSON.parse(readFileSync(join(installed, "package.json"), "utf8"));

	expect(result.stdout === "", "ロックの更新失敗時に成功を表示しました");
	expect(result.stderr.includes("lock-failed"), result.stderr);
	expect(result.stderr.includes("retry ruvo update"), result.stderr);
	expect(readFileSync(lock, "utf8") === JSON.stringify(updated), "解決済みのロックを変更しました");
	expect(manifest.dependencies.ruvo === updated.packages[""].dependencies.ruvo, "依存の指定がずれました");
	expect(manifest.dependencies.kept === "0.0.1" && manifest.version === "0.0.1", "他の版を変更しました");
	expect(placed.version === version, "手元の SDK に戻りませんでした");
	expect(readFileSync(sdkFile, "utf8") === readFileSync(local, "utf8"), "古い SDK が残りました");
}

/** 更新中の別の編集があれば、古いファイルで上書きせずに復旧方法を伝える。 */
function checkConcurrentEdit(npm: string, source: string, original: string): void {
	const path = join(app, "package.json");
	const edited = JSON.stringify({ ...JSON.parse(original), description: "another change" });

	writeFileSync(path, original);
	writeFileSync(npm, `#!/bin/sh\nprintf '%s' '${edited}' > package.json\nexit 1\n`);
	const result = update(source, false);

	expect(readFileSync(path, "utf8") === edited, "並行して編集した内容を消しました");
	expect(result.stderr.includes("package.json changed during the update"), result.stderr);
	expect(result.stderr.includes("retrying ruvo update"), result.stderr);
}

/** 公開版は番号だけ、手元の SDK は同じ本体の `ruvo version` と同じ表記になる。 */
function checkLabel(npm: string, source: string, version: string): void {
	const path = join(app, "package.json");
	const original = readFileSync(path);
	const result = run(["--version"], source);
	const label = result.stdout.trim().replace(/^ruvo /, "");

	expect(label.split(" ")[0] === version, result.stdout + result.stderr);
	writeFileSync(npm, `#!/bin/sh
if [ "$1" = install ]; then
	echo '{"name":"@ruvodev/core","version":"${version}"}' > node_modules/ruvo/package.json
fi
`);
	place("ruvo", "0.0.1");
	const published = update();

	expect(published.stdout.trim() === `ruvo 0.0.1 → ${version}`, `公開版の表示が違います: ${published.stdout}`);
	writeFileSync(path, original);
	place("ruvo", "0.0.1");
	const updated = update(source);

	expect(updated.stdout.trim() === `ruvo 0.0.1 → ${label}`, `開発版の表示が違います: ${updated.stdout}`);
}

/** クローンでの更新は、SDK と同じ文字列を使う他の値や既存の管理キーを壊さない。 */
function checkClone(npm: string): void {
	const source = join(work, "clone");
	const path = join(app, "package.json");
	const sdk = new URL("../packages/ruvo/package.json", import.meta.url);
	const { version } = JSON.parse(readFileSync(sdk, "utf8"));
	const original = JSON.stringify({
		version: "0.0.1", dependencies: { ruvo: "0.0.1", kept: "0.0.1" }, ruvoSdk: "manual",
	});

	mkdirSync(join(source, ".git"), { recursive: true });
	mkdirSync(join(source, "packages/ruvo/src"), { recursive: true });
	writeFileSync(join(source, "packages/ruvo/package.json"), JSON.stringify({ version }));
	writeFileSync(path, original);
	checkLabel(npm, source, version);

	const text = readFileSync(path, "utf8");
	const manifest = JSON.parse(text);

	expect(manifest.version === "0.0.1" && manifest.dependencies.kept === "0.0.1", "他の版を変更しました");
	expect(manifest.dependencies.ruvo === "npm:@ruvodev/core@<=" + version, "SDK 指定が違います");
	expect(manifest.ruvoSdk === "cli" && text.match(/"ruvoSdk"/g)?.length === 1, "管理キーが重複しました");

	// 準備後に npm が失敗したとき、元の指定を戻し、大量のログは末尾の診断だけを残す。
	writeFileSync(path, original);
	writeFileSync(npm, "#!/bin/sh\necho first-line\nprintf '%080000d' 0\necho last-line >&2\nexit 1\n");
	const failed = update(source, false);

	expect(readFileSync(path, "utf8") === original, "失敗後に書き換えが残りました");
	expect(!failed.stderr.includes("first-line") && failed.stderr.includes("last-line"), "ログの末尾が不正です");
	expect(failed.stderr.length < 70_000, "ログが上限を超えています");
	update(join(work, "no-source"), false);
	expect(readFileSync(path, "utf8") === original, "配布版の失敗後に書き換えが残りました");
	checkConcurrentEdit(npm, source, original);
	checkLockFailure(npm, source, original, version);
}

try {
	mkdirSync(app, { recursive: true });
	mkdirSync(bin);
	writeFileSync(join(app, "tsconfig.json"), "{}");
	writeFileSync(
		join(app, "package.json"),
		'{ "ruvoSdk": "cli", "dependencies": { "ruvo": "npm:@ruvodev/core@0.0.1", "moved": "^1.0.0", "kept": "^1.0.0" } }',
	);
	place("ruvo", "0.0.1");
	place("moved", "1.0.0");
	place("kept", "1.0.0");

	// `update` のときだけ 1 つの版を上げ、どの呼び出しでも余分な表示を出す npm の代わり。
	const npm = join(bin, "npm");

	writeFileSync(
		npm,
		`#!/bin/sh\necho npm-noise\nif [ "$1" = update ]; then echo '{"name":"moved","version":"1.1.0"}' > node_modules/moved/package.json; fi\n`,
	);
	chmodSync(npm, 0o755);

	const first = update();

	expect(first.stdout.trim() === "moved 1.0.0 → 1.1.0", `表示が違います: ${first.stdout}`);
	expect(!first.stderr.includes("npm-noise"), "道具の表示が残っています");
	expect(!first.stderr.includes("Checking packages"), "端末以外に経過が出ました");

	const second = update();

	expect(second.stdout.trim() === "No packages were updated", `表示が違います: ${second.stdout}`);
	checkClone(npm);
	console.log("ok");
} finally {
	rmSync(work, { recursive: true, force: true });
}
