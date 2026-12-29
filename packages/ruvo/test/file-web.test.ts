// ブラウザの保存領域とロックをテスト中だけ置き換えて、書き込み失敗と中止を再現する。
import { test } from "node:test";
import type { TestContext } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";
import type { Engine } from "ruvo/runtime";

installMockHost();
const engine = (globalThis as unknown as { __ruvo: Engine }).__ruvo;
engine.hostInfo = { name: "web", storage: false };
const { FileSystem: files } = await import("ruvo/files");

/** 一件のファイルに対する一時書き込みと確定を分ける。 */
class Entry {
	readonly kind = "file";
	bytes = new Uint8Array();
	beforeClose?: () => void;

	/** 内容のコピーと実際のサイズを提供する。 */
	async getFile() {
		return { size: this.bytes.length, arrayBuffer: async () => this.bytes.slice().buffer };
	}

	/** 途中で失敗したときは元の内容を保つ。 */
	async createWritable() {
		let staged = new Uint8Array();

		return {
			/** 完了通知の直前でキャンセルやエラーを差し込めるようにする。 */
			write: async (text: string) => {
				staged = new TextEncoder().encode(text);
				this.beforeClose?.();
			},
			/** 完成した内容を公開する。 */
			close: async () => { this.bytes = staged; },
			/** 一時領域を捨てる。 */
			abort: async () => { staged = new Uint8Array(); },
		};
	}
}

/** テスト用のディレクトリを実際の相対名で管理する。 */
class Directory {
	readonly children = new Map<string, Directory>();
	readonly entriesByName = new Map<string, Entry>();
	onCreate?: (entry: Entry) => void;

	/** ディレクトリの分離と、パスの文字が出現しないことを確認する。 */
	async getDirectoryHandle(name: string): Promise<Directory> {
		assert.match(name, /^(?:ruvo-[0-9a-f]{1,120}|files-v1)$/);

		if (!this.children.has(name)) {
			this.children.set(name, new Directory());
		}

		return this.children.get(name)!;
	}

	/** 未作成と作成を分ける。 */
	async getFileHandle(name: string, options?: { create: boolean }): Promise<Entry> {
		assert.match(name, /^(?:[0-9a-f]{2}){1,96}\.txt$/);
		const old = this.entriesByName.get(name);

		if (old) {
			return old;
		}

		if (!options?.create) {
			throw new DOMException("", "NotFoundError");
		}

		const entry = new Entry();

		this.entriesByName.set(name, entry);
		this.onCreate?.(entry);
		return entry;
	}

	/** 指定された一つのファイルを削除する。 */
	async removeEntry(name: string) {
		this.entriesByName.delete(name);
	}

	/** 本文を読まずに名前を返す。 */
	async *entries() {
		yield* this.entriesByName;
	}

	/** 最初に作られたファイルの保存先を取得する。 */
	leaf(): Directory {
		const first = this.children.values().next().value;

		return first ? first.leaf() : this;
	}
}

/** テスト終了時にグローバルの元の値と属性を復元する。 */
function expose(t: TestContext, key: string, value: unknown): void {
	const original = Object.getOwnPropertyDescriptor(globalThis, key);

	Object.defineProperty(globalThis, key, { configurable: true, value });
	t.after(() => {
		if (original) {
			Object.defineProperty(globalThis, key, original);
		} else {
			Reflect.deleteProperty(globalThis, key);
		}
	});
}

/** 保存領域とロックの呼び出しを分離し、並行要求を直列化する。 */
function browser(t: TestContext) {
	const root = new Directory();
	const location = { pathname: "/one/" };
	const store = { getDirectory: async () => root };
	let last = Promise.resolve();
	const locks = {
		/** 先の処理が完了し、まだ中止されていない場合にだけ操作を始める。 */
		request<T>(key: string, options: { signal: AbortSignal }, run: () => Promise<T>) {
			assert.ok(key.startsWith("ruvo.files.v1:"));
			const result = last.then(() => {
				options.signal.throwIfAborted();
				return run();
			});

			last = result.then(() => {}, () => {});
			return result;
		},
	};

	expose(t, "location", location);
	expose(t, "FileSystemFileHandle", Entry);
	expose(t, "navigator", { storage: store, locks });
	t.after(() => { delete engine.storageScope; });
	return { root, location, store };
}

test("Web は同名の競合を直列化し、開発用と配布先の領域を分離する", async (t) => {
	const { location } = browser(t);

	assert.ok(files.isAvailable());
	const key = "窓🪟";
	const text = "\uFEFFメモ\r\n\0";

	await Promise.all([
		files.writeText(key, text),
		assert.rejects(files.writeText(key, "二つ目"), { code: "exists" }),
	]);
	assert.equal(await files.readText(key), text);
	location.pathname = "/two/";
	assert.deepEqual(await files.list(), []);
	location.pathname = "/one/index.html";
	assert.deepEqual(await files.list(), [key]);
	engine.storageScope = "ab".repeat(32);
	assert.equal(await files.readText(key), null);
	await files.writeText(key, "開発");
	engine.storageScope = "ef".repeat(32);
	assert.equal(await files.readText(key), null);
	delete engine.storageScope;
	await files.remove(key);
	await files.remove(key);
	assert.deepEqual(await files.list(), []);
});

test("新規作成中の容量超過で空ファイルを残さず、差し替えの中止で前の内容を保つ", async (t) => {
	const { root } = browser(t);

	await files.list();
	const folder = root.leaf();

	folder.onCreate = (entry) => {
		entry.beforeClose = () => { throw new DOMException("", "QuotaExceededError"); };
	};
	await assert.rejects(files.writeText("a", "x"), { code: "too_large" });
	assert.equal(folder.entriesByName.size, 0);
	folder.onCreate = undefined;
	await files.writeText("a", "旧");
	const old = folder.entriesByName.get("61.txt")!;

	old.beforeClose = () => action.cancel();
	const action = files.writeText("a", "新", { overwrite: true });

	await assert.rejects(action, { code: "cancelled" });
	assert.equal(await files.readText("a"), "旧");
	old.bytes = new Uint8Array([255]);
	await assert.rejects(files.readText("a"), { code: "corrupt" });
	old.bytes = new Uint8Array(262145);
	await assert.rejects(files.readText("a"), { code: "corrupt" });
});

test("Web の拒否や利用不能を未登録として扱わない", async (t) => {
	const { store } = browser(t);

	store.getDirectory = async () => { throw new DOMException("", "NotAllowedError"); };
	await assert.rejects(files.readText("a"), { code: "denied" });
	expose(t, "isSecureContext", false);
	assert.equal(files.isAvailable(), false);
	await assert.rejects(files.list(), { code: "unavailable" });
});

test("別の書き込みで本文が変わっていれば、Web Locks の中で更新を取りやめる", async (t) => {
	browser(t);
	const swap = files.compareAndSwapText;

	assert.equal(await swap("a", null, ""), true);
	assert.equal(await swap("a", null, "別件"), false);
	assert.deepEqual(await Promise.all([swap("a", "", "先"), swap("a", "", "後")]), [true, false]);
	assert.equal(await files.readText("a"), "先");
	assert.equal(await swap("a", "先", "次"), true);
	assert.equal(await files.readText("a"), "次");
});
