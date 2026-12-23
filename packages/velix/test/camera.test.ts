// OS の撮影画面とファイル選択を開かず、画面の押下から受け取る結果と解放を確認する。
import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";
import type { Engine } from "velix/runtime";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as unknown as { __velix: Engine }).__velix;
const cleanup: (() => void)[] = [];
engine.onDispose = (fn) => { cleanup.push(fn); };
const { render } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { Camera } = await import("velix/device");
const { createCameraMock } = await import("velix/camera-mock");
const { imageDimensions } = await import("velix/camera-size");
const { Permissions } = await import("velix/notifications");

/** 操作の直前にボタンを作り、本物の SDK のイベント判定を通す。 */
function press<T>(handler: () => T): T {
	let value!: T;

	/** ボタンが返した処理を呼び出し元から中止できるようにする。 */
	function run(): void { value = handler(); }
	render(jsx("button", { onPress: run, children: "撮影する" }));
	host.emit(host.root!.id, "click");
	return value;
}

/** 登録時のホストの窓口を試験終了時に復元する。 */
function native(t: TestContext): unknown[][] {
	const original = engine.commit;

	engine.hostInfo = { name: "android", storage: false, camera: true, notifications: true };
	const ops: unknown[][] = [];

	engine.commit = (batch) => {
		if (batch[0][0] === "camera") {
			ops.push(...batch);
		} else {
			original(batch);
		}
	};
	t.after(() => { engine.commit = original; });
	return ops;
}

test("非対応、押下なし、撮影と通知の同時申請、二重起動を区別する", async (t) => {
	engine.hostInfo = { name: "ios", storage: false };
	assert.equal(Camera.isAvailable(), false);
	await assert.rejects(press(Camera.capture), { code: "unavailable" });
	const ops = native(t);

	await assert.rejects(Camera.capture(), { code: "denied" });
	const [photo, prompt] = press(() => [Camera.capture(), Permissions.request("notifications")] as const);

	await assert.rejects(prompt, { code: "denied" });
	await assert.rejects(press(Camera.capture), { code: "busy" });
	photo.cancel();
	await assert.rejects(photo, { code: "cancelled" });
	assert.deepEqual(ops, [["camera", engine.deviceId, "capture"], ["camera", engine.deviceId, "cancel"]]);
});

test("端末の返答を検査し、失敗時は既存の参照を維持して成功したら一度だけ置換する", async (t) => {
	const ops = native(t);

	/** 引数に応じた OS の応答を返す。 */
	async function reply(src: string, width = 32, height = 24) {
		const task = press(Camera.capture);

		await Promise.resolve();
		engine.deviceResult!({ id: engine.deviceId!, value: JSON.stringify({ src, width, height }) });
		return task;
	}
	const first = await reply("velix-photo:1");

	assert.equal(first.width, 32);
	await assert.rejects(reply("file:///private.png"), { code: "io" });
	await assert.rejects(reply("velix-photo:0"), { code: "io" });
	await assert.rejects(reply("velix-photo:2", 0), { code: "io" });
	await assert.rejects(reply("velix-photo:3", 12, 641), { code: "io" });
	assert.equal(ops.some((op) => op[2] === "release"), false);
	const next = await reply("velix-photo:4", 640);

	first.release();
	next.release();
	next.release();
	assert.deepEqual(ops.filter((op) => op[2] === "release"), [
		["camera", 0, "release", "velix-photo:1"], ["camera", 0, "release", "velix-photo:4"],
	]);
});

test("操作直後とモジュール破棄時の中止では遅れた結果を採用しない", async (t) => {
	const ops = native(t);
	const first = press(Camera.capture);

	first.cancel();
	await assert.rejects(first, { code: "cancelled" });
	assert.deepEqual(ops, []);
	const pending = press(Camera.capture);

	await Promise.resolve();
	const id = engine.deviceId!;

	for (const fn of cleanup) {
		fn();
	}

	await assert.rejects(pending, { code: "cancelled" });
	assert.deepEqual(ops.at(-1), ["camera", id, "cancel"]);
	engine.deviceResult?.({ id, value: "late" });
});

test("撮影の代役は同梱画像だけを受け付けて OS に触れず、中止や拒否も試せる", async () => {
	const sample = { src: "velix-asset:note.png", width: 3, height: 5 };
	const mock = createCameraMock(sample);
	const job = mock.capture();

	job.cancel();
	await assert.rejects(job, { code: "cancelled" });
	assert.equal((await mock.capture()).src, sample.src);
	await assert.rejects(createCameraMock({ ...sample, src: "file:///x" }).capture(), { code: "invalid" });
	await assert.rejects(createCameraMock("denied").capture(), { code: "denied" });
	assert.equal(createCameraMock("unavailable").isAvailable(), false);
});

/** PNG の寸法検査部分だけを用意する。画素のデコードはブラウザの代役で検査する。 */
function png(width: number, height: number): ArrayBuffer {
	const out = new Uint8Array(24);

	out.set([137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82]);
	const view = new DataView(out.buffer);

	view.setUint32(16, width);
	view.setUint32(20, height);
	return out.buffer;
}

test("JPEG の区間と PNG の寸法を検査し、過大な画素や切り詰めたヘッダーを拒否する", () => {
	const jpeg = new Uint8Array([
		255, 216, 255, 225, 0, 4, 1, 2, 255, 194, 0, 8, 8, 0, 12, 0, 25, 1,
	]);

	assert.deepEqual(imageDimensions("image/jpeg", jpeg.buffer), { width: 25, height: 12 });

	for (let i = 0; i < jpeg.length; i++) {
		assert.throws(() => imageDimensions("image/jpeg", jpeg.buffer.slice(0, i)), { code: "corrupt" });
	}

	jpeg[5] = 0;
	assert.throws(() => imageDimensions("image/jpeg", jpeg.buffer), { code: "corrupt" });
	assert.throws(() => imageDimensions("image/jpeg", png(1, 2)), { code: "corrupt" });
	assert.throws(() => imageDimensions("image/png", png(8192, 8192)), { code: "too_large" });
	assert.throws(() => imageDimensions("image/png", png(0, 1)), { code: "corrupt" });
});

/** 実際のブラウザや端末には接続しない。グローバル値を試験の間だけ置き換える。 */
function replace(t: TestContext, key: string, value: unknown): void {
	const previous = Object.getOwnPropertyDescriptor(globalThis, key);

	Object.defineProperty(globalThis, key, { configurable: true, value });
	t.after(() => {
		if (previous) {
			Object.defineProperty(globalThis, key, previous);
		} else {
			Reflect.deleteProperty(globalThis, key);
		}
	});
}

/** ファイル入力欄と画像の変換処理を記録し、元画像を URL にしないことを確認する。 */
function browser(t: TestContext) {
	engine.hostInfo = { name: "web", storage: false };
	const events: unknown[] = [];
	const input = {
		files: [new Blob([png(1200, 900)], { type: "image/png" })],
		type: "", accept: "", onchange: null as (() => void) | null, oncancel: null as (() => void) | null,
		/** 希望するレンズの指定を記録する。 */
		setAttribute(name: string, value: string) { events.push([name, value]); },
		/** ファイル選択を開始した回数を数える。 */
		showPicker() { events.push("open"); },
	};
	const canvas = {
		width: 0, height: 0,
		/** 描いた画像の寸法を記録する。 */
		getContext() { return { drawImage: () => events.push([canvas.width, canvas.height]) }; },
		/** 元のファイルと区別できる出力を返す。 */
		toBlob(done: (value: string) => void) { done("再出力"); },
	};

	replace(t, "isSecureContext", true);
	replace(t, "document", { createElement: (name: string) => name === "input" ? input : canvas });
	replace(t, "createImageBitmap", async () => ({
		width: 900, height: 1200, close: () => events.push("closed"),
	}));
	replace(t, "URL", {
		/** プレビューに変換済みのデータだけを受け取る。 */
		createObjectURL(data: unknown) { events.push(data); return "blob:my-preview"; },
		/** 解放された URL と回数を記録する。 */
		revokeObjectURL(src: string) { events.push(["release", src]); },
	});
	return { events, input };
}

test("Web の選択で向きを反映したプレビューだけを残し、解放後は参照を無効にする", async (t) => {
	const { events, input } = browser(t);

	assert.equal(Camera.isAvailable(), true);
	assert.deepEqual(events, []);
	const job = press(Camera.capture);

	await Promise.resolve();
	assert.equal(input.type, "file");
	assert.equal(input.accept, "image/jpeg,image/png");
	input.onchange!();
	const photo = await job;

	assert.deepEqual([photo.width, photo.height], [480, 640]);
	photo.release();
	photo.release();
	assert.deepEqual(events, [
		["capture", "environment"], "open", [480, 640], "再出力", "closed", ["release", "blob:my-preview"],
	]);
});

test("ファイル選択の中止、形式不正、変換中の取り消しと操作期限を扱う", async (t) => {
	const { events, input } = browser(t);
	const cancelled = press(Camera.capture);

	await Promise.resolve();
	input.oncancel!();
	await assert.rejects(cancelled, { code: "cancelled" });
	const bad = press(Camera.capture);

	await Promise.resolve();
	input.files = [new Blob(["<svg>"], { type: "image/svg+xml" })];
	input.onchange!();
	await assert.rejects(bad, { code: "invalid" });
	const slow = press(Camera.capture);

	await Promise.resolve();
	input.files = [new Blob([png(1200, 900)], { type: "image/png" })];
	input.onchange!();
	slow.cancel();
	await assert.rejects(slow, { code: "cancelled" });
	assert(!events.includes("再出力"));
	replace(t, "navigator", { userActivation: { isActive: false } });
	await assert.rejects(press(Camera.capture), { code: "denied" });
	replace(t, "isSecureContext", false);
	assert.equal(Camera.isAvailable(), false);
});
