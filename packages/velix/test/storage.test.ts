// 永続化の代役、ブラウザとネイティブの失敗、端末の変更通知を確認する。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";
import type { Engine } from "velix/runtime";

const mock = installMockHost();
const engine = (globalThis as unknown as { __velix: Engine }).__velix;
const { Storage, createMemoryStorage, DeviceError } = await import("velix/storage");
const { Platform, SystemTheme, Keyboard } = await import("velix/device");

/** 実際のファイルや端末の設定には触れず、使える機能だけを切り替える。 */
function device(name: string, storage = false): void {
	engine.hostInfo = { name, storage };
}

test("保存先が無いときに、メモリへの保存を成功と誤認させない", async () => {
	device("headless");
	assert.equal(Storage.isAvailable(), false);
	await assert.rejects(Storage.set("theme", "dark"), { code: "unavailable" });
	const a = createMemoryStorage();
	const b = createMemoryStorage();

	assert.ok(a.isAvailable());

	for (const key of ["__proto__", "constructor", "../色", "背景🎨"]) {
		assert.equal(await a.get(key), null);
		assert.equal(await a.set(key, ""), undefined);
		assert.equal(await a.get(key), "");
		assert.equal(await b.get(key), null);
		await a.set(key, "桜🌸");
		assert.equal(await a.get(key), "桜🌸");
		await a.remove(key);
		await a.remove(key);
		assert.equal(await a.get(key), null);
	}
});

test("UTF-8 の上限を守り、不正なキーや型を拒否しても前の値は残る", async () => {
	const store = createMemoryStorage();
	const key = "鍵".repeat(32);
	const value = "🌸".repeat(16384);

	await store.set(key, value);
	await assert.rejects(store.set(key, value + "a"), { code: "too_large" });
	await assert.rejects(store.get(key + "a"), { code: "too_large" });

	for (const wrong of ["", " \t", "\u3000", "a\0b", "\x7f", "\ud800", 42, null]) {
		await assert.rejects(store.get(wrong as string), { code: "invalid" });
	}

	await assert.rejects(store.set(key, 123 as unknown as string), { code: "invalid" });
	await assert.rejects(store.set(key, "\udfff"), { code: "invalid" });
	assert.equal(await store.get(key), value);
});

test("項目数と JSON 全体の上限を超える更新は反映しない", async () => {
	const store = createMemoryStorage();

	for (let i = 0; i < 256; i++) {
		await store.set(String(i), ".");
	}

	await assert.rejects(store.set("257", "x"), { code: "too_large" });
	await store.remove("0");
	await store.set("257", "x");

	for (let i = 1; i < 16; i++) {
		await store.set(String(i), "a".repeat(65536));
	}

	await assert.rejects(store.set("16", "a".repeat(65536)), { code: "too_large" });
	assert.equal(await store.get("16"), ".");
});

test("実行前の中止は書き込まず、完了後の中止は結果を変えない", async () => {
	const store = createMemoryStorage();
	const save = store.set("theme", "dark");

	save.cancel();
	save.cancel();
	await assert.rejects(save, { code: "cancelled" });
	assert.equal(await store.get("theme"), null);
	const done = store.set("theme", "light");

	await done;
	done.cancel();
	assert.equal(await store.get("theme"), "light");
});

test("ホストの完了を依頼ごとに配り、中止後の結果や未知のエラーを通さない", async (t) => {
	device("ios", true);
	const sent: unknown[][] = [];

	t.mock.method(engine, "commit", (ops: unknown[][]) => { sent.push(...ops); });
	assert.ok(Storage.isAvailable());
	const first = Storage.get("a");
	const second = Storage.get("b");

	await Promise.resolve();
	const [a, b] = sent.map((op) => op[1] as number);

	assert.notEqual(a, b);
	first.cancel();
	await assert.rejects(first, { code: "cancelled" });
	assert.deepEqual(sent[2], ["storage", a, "cancel"]);
	engine.deviceResult!({ id: a, value: "遅れて到着" });
	engine.deviceResult!({ id: b, value: "正しい値" });
	assert.equal(await second, "正しい値");
	const third = Storage.remove("c");

	await Promise.resolve();
	engine.deviceResult!({ id: engine.deviceId!, value: null, error: "__proto__" });
	await assert.rejects(third, (e) => e instanceof DeviceError && e.code === "io");
});

test("連続する依頼の数を制限し、完了後は再び受け付ける", async (t) => {
	device("macos", true);
	t.mock.method(engine, "commit", () => {});
	const reads = Array.from({ length: 64 }, () => Storage.get("key"));

	await assert.rejects(Storage.get("overflow"), { code: "busy" });

	for (const read of reads) {
		read.cancel();
	}

	await Promise.all(reads.map((read) => assert.rejects(read, { code: "cancelled" })));
	const next = Storage.get("key");

	await Promise.resolve();
	engine.deviceResult!({ id: engine.deviceId!, value: null });
	assert.equal(await next, null);
});

/** テスト中だけグローバルに代役を置く。Node が備える値があれば終了時に元に戻す。 */
function override(name: string, property: PropertyDescriptor): () => void {
	const original = Object.getOwnPropertyDescriptor(globalThis, name);

	Object.defineProperty(globalThis, name, { configurable: true, ...property });
	return () => {
		if (original) {
			Object.defineProperty(globalThis, name, original);
		} else {
			Reflect.deleteProperty(globalThis, name);
		}
	};
}

test("Web の設定は配布先ごとに分かれ、破損した辞書は上書きしない", async (t) => {
	device("web");
	const location = { pathname: "/one/" };
	const data = new Map<string, string>();
	const storage = {
		getItem: (key: string) => data.get(key) ?? null,
		setItem: (key: string, value: string) => data.set(key, value),
	};

	t.after(override("location", { value: location }));
	t.after(override("localStorage", { value: storage }));
	await Storage.set("a", "白");
	location.pathname = "/two/";
	assert.equal(await Storage.get("a"), null);
	await Storage.set("a", "黒");
	location.pathname = "/one/index.html";
	assert.equal(await Storage.get("a"), "白");
	engine.storageScope = "a".repeat(64);
	assert.equal(await Storage.get("a"), null);
	await Storage.set("a", "青");
	engine.storageScope = "b".repeat(64);
	assert.equal(await Storage.get("a"), null);
	engine.storageScope = "a".repeat(64);
	assert.equal(await Storage.get("a"), "青");
	delete engine.storageScope;
	assert.equal(await Storage.get("a"), "白");
	const key = "velix.settings.v1:/one/";

	for (const broken of ["{", "[]", '{"key":42}', '{"":"a"}']) {
		data.set(key, broken);
		await assert.rejects(Storage.set("a", "赤"), { code: "corrupt" });
		assert.equal(data.get(key), broken);
	}
});

test("ブラウザのアクセス拒否や容量不足は判別できる", async (t) => {
	device("web");
	t.after(override("location", { value: { pathname: "/" } }));
	t.after(override("localStorage", {
		/** ブラウザのポリシーにより読み取れない状態。 */
		get() { throw Object.assign(new Error(), { name: "SecurityError" }); },
	}));
	assert.equal(Storage.isAvailable(), false);
	await assert.rejects(Storage.get("key"), { code: "denied" });
	Object.defineProperty(globalThis, "localStorage", { configurable: true, value: {
		getItem: () => null,
		/** 空き容量が足りず、読み取りだけできる状態。 */
		setItem() { throw Object.assign(new Error(), { name: "QuotaExceededError" }); },
	} });
	assert.equal(Storage.isAvailable(), true);
	await assert.rejects(Storage.set("key", "value"), { code: "too_large" });
});

test("配色とキーボードは値が変わったときだけ通知し、購読を解除できる", () => {
	device("other");
	assert.equal(Platform.name, "unknown");
	device("android");
	assert.ok(Platform.is("android"));
	const colors: string[] = [];
	const heights: number[] = [];

	mock.emit(0, "viewport", { colorScheme: "light", keyboardHeight: 0 });
	const off = SystemTheme.subscribe((next) => colors.push(next));
	const hide = Keyboard.subscribe((next) => heights.push(next));

	mock.emit(0, "viewport", { colorScheme: "dark", keyboardHeight: 140 });
	mock.emit(0, "viewport", { colorScheme: "dark", keyboardHeight: 140 });
	mock.emit(0, "viewport", { keyboardHeight: 156 });
	assert.equal(SystemTheme.current, "dark");
	assert.ok(Keyboard.visible);
	off();
	hide();
	mock.emit(0, "viewport", { colorScheme: "light", keyboardHeight: 0 });
	assert.deepEqual(colors, ["dark"]);
	assert.deepEqual(heights, [140, 156]);
	assert.equal(Keyboard.visible, false);
});
