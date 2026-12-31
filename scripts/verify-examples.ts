/**
 * ガイドに掲載した TSX と設定を取り出し、生成直後のプロジェクトで実行する。
 * 作業フォルダにはテスト専用の一時ディレクトリを使う。
 */
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const scratch = mkdtempSync(join(tmpdir(), "ruvo-examples-"));
const project = join(scratch, "example");

/** ruvo inspect --json のうち、照合に使う項目。 */
type Inspection = {
	entry: string;
	bundleBytes: number;
	modules: { id: string }[];
	lazyModules: string[];
	styles: unknown[];
	nativeFeatures: Record<string, boolean | Record<string, boolean>>;
	ui: Record<string, unknown>;
};

/** 各ガイドの例では使わない、OS のサービスへの接続。 */
const unusedServices = {
	network: false, websocket: false, secrets: false, biometrics: false, share: false, widgets: false,
	audio: false,
	video: false,
	clipboard: false,
	picker: false,
	gif: false,
	jpeg: false,
	png: false,
	svg: false,
	webp: false,
	native: {
		app: false,
		apple_sign_in: false,
		background: false,
		calendar: false,
		contacts: false,
		live_activities: false,
		mac: false,
		map: false,
		motion: false,
		pdf: false,
		photos: false,
		purchases: false,
		push: false,
		quick_look: false,
		review: false,
		symbol: false,
		system: false,
		tab_bar: false,
		web_view: false,
	},
};

/** 最初の TypeScript または TSX コードブロックを抽出する。 */
function snippet(file: string): string {
	const text = readFileSync(file, "utf8");
	const match = text.match(/```tsx?\n([\s\S]*?)\n```/);

	assert(match, file);
	return match[1] + "\n";
}

/** 標準出力は JSON の検証にも使えるよう文字列で受け取る。 */
function run(...args: string[]): string {
	return execFileSync(cli, args, {
		cwd: project,
		encoding: "utf8",
		stdio: ["ignore", "pipe", "inherit"],
	});
}

/** 同じ操作は同じ画面になり、値の違いは実際の画素にも現れることを照合する。 */
function snapshots(): void {
	const capture = (name: string, count: number): Buffer => {
		const path = join(scratch, name + ".png");
		const actions = Array.from({ length: count }, () => ["--press", "＋"]).flat();

		run("test", "--frozen", ...actions, "--expect", String(count), "--snapshot", path);

		const data = readFileSync(path);

		assert.deepEqual([...data.subarray(0, 8)], [137, 80, 78, 71, 13, 10, 26, 10]);
		assert.equal(data.readUInt32BE(16), 800);
		assert.equal(data.readUInt32BE(20), 600);
		return data;
	};

	const first = capture("one", 1);

	assert.deepEqual(capture("repeat", 1), first);
	assert.notDeepEqual(capture("two", 2), first);

	const output = join(scratch, "failed.png");
	const quiet = { cwd: project, stdio: "pipe" as const };

	assert.throws(() =>
		execFileSync(cli, ["test", "--expect", "不一致", "--snapshot", output], quiet));
	assert(!existsSync(output));

	const existing = join(scratch, "one.png");

	assert.throws(() => execFileSync(cli, ["test", "--snapshot", existing], quiet));
	assert.deepEqual(readFileSync(existing), first);
}

try {
	execFileSync(cli, ["init", project]);

	const entry = join(project, "src/App.tsx");

	// 生成直後の画面は、その文言と部品で確かめる。
	run("check");
	run("lint");
	run("format", "--check");
	run("test", "--expect", "Hello Ruvo");

	// 増減、リセット、画像の照合は、カウンターのサンプルを一時プロジェクトに写して行う。
	cpSync("examples/counter/src", join(project, "src"), { recursive: true });

	const original = readFileSync(entry, "utf8");

	run("check");
	run("test", "--press", "＋", "--press", "リセット", "--expect", "0");
	snapshots();
	writeFileSync(join(project, "ruvo.config.ts"), snippet("docs/api/configuration.md"));

	writeFileSync(entry, snippet("docs/api/README.md"));
	run("test", "--press", "増やす", "--expect", "1 の 2 倍は 2");

	writeFileSync(entry, snippet("docs/api/router.md"));
	run("test", "--press", "本を開く", "--expect", "光の地図");
	run("test", "--press", "本を開く", "--press", "本棚へ", "--expect", "本を開く");

	const routeInfo: Inspection = JSON.parse(run("inspect", "--json"));

	assert(routeInfo.modules.some((item) => item.id === "ruvo/router"));

	writeFileSync(entry, snippet("docs/api/storage.md"));
	run("test", "--press", "ダークを保存", "--expect", "dark");

	const storeInfo: Inspection = JSON.parse(run("inspect", "--json"));

	assert(storeInfo.modules.some((item) => item.id === "ruvo/storage"));
	assert(!storeInfo.modules.some((item) => item.id === "ruvo/router"));
	assert.deepEqual(storeInfo.nativeFeatures, {
		storage: true, files: false, haptics: false,
		notifications: false, camera: false, location: false,
		...unusedServices,
	});

	writeFileSync(entry, snippet("docs/api/files.md"));
	run("test", "--press", "メモを保存", "--expect", "雨のち晴れ");

	const files: Inspection = JSON.parse(run("inspect", "--json"));

	assert.deepEqual(files.nativeFeatures, {
		storage: false, files: true, haptics: false,
		notifications: false, camera: false, location: false,
		...unusedServices,
	});
	assert(files.modules.some((item) => item.id === "ruvo/files"));
	assert(!files.modules.some((item) => item.id === "ruvo/storage"));

	writeFileSync(entry, snippet("docs/api/device.md"));
	run("test", "--press", "色コードをコピー", "--expect", "コピーには対応していません");
	run("test", "--press", "触覚を試す", "--expect", "触覚には対応していません");

	const colors: Inspection = JSON.parse(
		run("inspect", "--json", "--root", resolve("examples/device")),
	);

	assert.deepEqual(colors.lazyModules, ["src/values.ts"]);

	const deviceInfo: Inspection = JSON.parse(run("inspect", "--json"));

	assert.deepEqual(deviceInfo.lazyModules, []);
	assert(!colors.modules.some((m) => m.id === "ruvo/animation"));

	const motion: Inspection = JSON.parse(
		run("inspect", "--json", "--root", resolve("examples/motion")),
	);

	assert(motion.modules.some((m) => m.id === "ruvo/animation"));
	assert.deepEqual(deviceInfo.nativeFeatures, {
		storage: false, files: false, haptics: true,
		notifications: false, camera: false, location: false,
		...unusedServices,
		clipboard: true,
	});
	assert(deviceInfo.modules.some((item) => item.id === "ruvo/clipboard"));
	assert(!deviceInfo.modules.some((item) => item.id === "ruvo/environment"));

	writeFileSync(entry, snippet("docs/api/notifications.md"));
	run("test", "--press", "許可を確認", "--press", "一件送る", "--expect", "記録 1 件");

	const fake: Inspection = JSON.parse(run("inspect", "--json"));

	assert(!fake.nativeFeatures.notifications);
	assert(fake.modules.some((item) => item.id === "ruvo/notification-mock"));

	const real: Inspection = JSON.parse(
		run("inspect", "--json", "--root", resolve("examples/notifications")),
	);

	assert.deepEqual(real.nativeFeatures, {
		storage: false, files: false, haptics: false,
		notifications: true, camera: false, location: false,
		...unusedServices,
	});
	assert(!real.modules.some((item) => item.id === "ruvo/notification-mock"));

	writeFileSync(entry, snippet("docs/api/camera.md"));
	run("test", "--press", "撮影を試す", "--expect", "撮影は許可されませんでした");

	const fakePhoto: Inspection = JSON.parse(run("inspect", "--json"));

	assert(!fakePhoto.nativeFeatures.camera);
	assert(fakePhoto.modules.some((item) => item.id === "ruvo/camera-mock"));
	assert(!fakePhoto.modules.some((item) => item.id === "ruvo/camera-web"));

	const photo: Inspection = JSON.parse(
		run("inspect", "--json", "--root", resolve("examples/camera")),
	);

	assert.deepEqual(photo.nativeFeatures, {
		storage: false, files: false, haptics: false,
		notifications: false, camera: true, location: false,
		...unusedServices,
	});
	assert(!photo.modules.some((item) => item.id === "ruvo/camera-mock"));

	writeFileSync(entry, snippet("docs/api/location.md"));
	run("test", "--press", "座標を試す", "--expect", "12.35 / -45.68");

	const fakeLocation: Inspection = JSON.parse(run("inspect", "--json"));

	assert(!fakeLocation.nativeFeatures.location);
	assert(fakeLocation.modules.some((item) => item.id === "ruvo/location-mock"));
	assert(!fakeLocation.modules.some((item) => item.id === "ruvo/location-web"));

	const location: Inspection = JSON.parse(
		run("inspect", "--json", "--root", resolve("examples/location")),
	);

	assert(location.nativeFeatures.location);
	assert(location.modules.some((item) => item.id === "ruvo/location-web"));
	assert(!location.modules.some((item) => item.id === "ruvo/location-mock"));

	const code = snippet("docs/tutorials/counter.md");
	const tutorial = original.replace(/\/\*\*\s*\* カウントを1増加[\s\S]*?\n\t\}/, () => code);

	assert.notEqual(tutorial, original);
	writeFileSync(entry, tutorial);
	run("test", "--press", "＋", "--press", "＋", "--expect", "4");
	run("test", "--press", "＋", "--press", "−", "--expect", "1");
	run("test", "--press", "＋", "--press", "リセット", "--expect", "0");

	const info: Inspection = JSON.parse(run("inspect", "--json"));

	assert.equal(info.entry, "src/App.tsx");
	assert.deepEqual(info.ui["src/App.tsx"], {
		staticElements: 2, staticLeaves: 2, dynamicElements: 6,
	});
	assert.deepEqual(info.nativeFeatures, {
		storage: false, files: false, haptics: false,
		notifications: false, camera: false, location: false,
		...unusedServices,
	});

	const unused = ["ruvo/router", "ruvo/storage", "ruvo/device", "ruvo/animation"];

	assert(!info.modules.some((item) => unused.includes(item.id)));
	assert(info.modules.length >= 2 && info.styles.length === 1 && info.bundleBytes > 0);

	const times: { iterations: number; median: number }[] = JSON.parse(
		run("benchmark", "--iterations", "5", "--json"),
	);

	assert.equal(times.length, 2);
	assert(times.every((sample) => sample.iterations === 5 && sample.median >= 0));
	console.log("導入・設定・SDK・画面遷移・設定保存・ファイル・端末操作・通知・撮影・位置・カウンターの掲載例が通りました");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
