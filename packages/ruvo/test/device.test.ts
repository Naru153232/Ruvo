// 利用者のクリップボードや振動機能を使わずに、端末操作をテストする。
import { test } from "node:test";
import assert from "node:assert/strict";
import type { TestContext } from "node:test";
import type { DeviceTask, ImpactStyle } from "ruvo/device";
import type { Engine } from "ruvo/runtime";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as unknown as { __ruvo: Engine }).__ruvo;
const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { Clipboard, Haptics } = await import("ruvo/device");

/** テストに限り書き込んだ内容と利用者の操作状態を記録する。 */
function browser(t: TestContext) {
	engine.hostInfo = { name: "web", storage: false };
	const writes: string[] = [];
	const previous = Object.getOwnPropertyDescriptor(globalThis, "navigator");
	const navigator = {
		userActivation: { isActive: true },
		clipboard: {
			/** OS へ転送しない。 */
			async writeText(text: string): Promise<void> {
				writes.push(text);
			},
		},
	};

	Object.defineProperty(globalThis, "navigator", { configurable: true, value: navigator });
	t.after(() => {
		if (previous) {
			Object.defineProperty(globalThis, "navigator", previous);
		} else {
			Reflect.deleteProperty(globalThis, "navigator");
		}
	});
	return { writes, navigator };
}

/** 実際の SDK に押下か長押しを伝え、処理中に発行した依頼を受け取る。 */
function press<T>(handler: () => T, type = "click"): T {
	let result!: T;
	const action = () => { result = handler(); };

	render(jsx("button", {
		onPress: action,
		onLongPress: action,
		onAccessibilityTap: action,
		children: "操作",
	}));
	host.emit(host.root!.id, type);
	return result;
}

test("非対応のホストでは処理の成功を返さない", async () => {
	engine.hostInfo = { name: "headless", storage: false };
	assert.equal(Clipboard.isAvailable(), false);
	assert.equal(Haptics.isAvailable(), false);
	await assert.rejects(press(() => Clipboard.writeText("a")), { code: "unavailable" });
	await assert.rejects(press(() => Haptics.impact("light")), { code: "unavailable" });
	await assert.rejects(press(() => Haptics.impact("invalid" as ImpactStyle)), { code: "invalid" });
});

test("Web は押下と長押しの間に一度だけ書き込み、遅延呼び出しは拒否する", async (t) => {
	const { writes } = browser(t);

	assert.equal(Clipboard.isAvailable(), true);
	assert.equal(Haptics.isAvailable(), false);
	await assert.rejects(Clipboard.writeText("起動時"), { code: "denied" });
	const [first, duplicate] = press(() => [Clipboard.writeText("朝🌄"), Clipboard.writeText("重複")]);

	await first;
	await assert.rejects(duplicate, { code: "denied" });
	await press(() => Clipboard.writeText("夜"), "longpress");
	await press(() => Clipboard.writeText("星"), "accessibilitytap");
	const late = press(() => Promise.resolve().then(() => Clipboard.writeText("後から")));

	await assert.rejects(late, { code: "denied" });
	assert.deepEqual(writes, ["朝🌄", "夜", "星"]);
});

test("不正な文字列、容量超過、取り消した要求はブラウザに届かない", async (t) => {
	const { writes } = browser(t);
	const cancelled = press(() => Clipboard.writeText("キャンセル"));

	cancelled.cancel();
	await assert.rejects(cancelled, { code: "cancelled" });

	for (const text of [null, 123, "\ud800", "a\0b"]) {
		await assert.rejects(press(() => Clipboard.writeText(text as string)), { code: "invalid" });
	}

	const full = "✨".repeat(21845) + "x";

	await assert.rejects(press(() => Clipboard.writeText(full + "x")), { code: "too_large" });
	assert.deepEqual(writes, []);
	await press(() => Clipboard.writeText(full));
	assert.deepEqual(writes, [full]);
});

test("操作の失効と OS の拒否を区別して扱い、入力内容をエラーに加えない", async (t) => {
	const { writes, navigator } = browser(t);

	navigator.userActivation.isActive = false;
	await assert.rejects(press(() => Clipboard.writeText("失効")), { code: "denied" });
	assert.equal(writes.length, 0);
	navigator.userActivation.isActive = true;
	navigator.clipboard.writeText = async () => {
		throw Object.assign(new Error("入力内容"), { name: "NotAllowedError" });
	};
	await assert.rejects(press(() => Clipboard.writeText("入力内容")), {
		code: "denied", message: "利用が許可されていません",
	});
});

test("許可待ちの中止後に到着する成功通知は無視する", async (t) => {
	const { navigator } = browser(t);
	let resolve!: () => void;

	navigator.clipboard.writeText = () => new Promise<void>((finish) => { resolve = finish; });
	const job = press(() => Clipboard.writeText("許可待ち"));

	await Promise.resolve();
	job.cancel();
	resolve();
	await assert.rejects(job, { code: "cancelled" });
});

test("同じ押下からの触覚とコピーは一件ずつ受理し、それぞれに成否を返す", async (t) => {
	engine.hostInfo = { name: "android", storage: false, clipboardWrite: true, haptics: true };
	assert.ok(Clipboard.isAvailable() && Haptics.isAvailable());
	let copied!: DeviceTask<void>;
	let tapped!: DeviceTask<void>;
	const commit = engine.commit;
	const sent: unknown[][] = [];

	t.mock.method(engine, "commit", (ops: unknown[][]) => {
		if (ops[0]?.[0] === "device") {
			sent.push(...ops);
		} else {
			commit(ops);
		}
	});
	press(() => {
		copied = Clipboard.writeText("灯台");
		tapped = Haptics.impact("light");
	});
	await Promise.resolve();
	assert.deepEqual(sent.map((op) => op.slice(2)), [["copy", "灯台"], ["impact", "light"]]);
	engine.deviceResult!({ id: Number(sent[1][1]), value: null, error: "denied" });
	engine.deviceResult!({ id: Number(sent[0][1]), value: null });
	await copied;
	await assert.rejects(tapped, { code: "denied" });
});
