// Web の戻る・進むを再現する。履歴が使えない場合も画面が壊れないことを調べる。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";
import type { NavigationSnapshot } from "velix/router";

const host = installMockHost();
const { render, state } = await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { Screen, Router, router } = await import("velix/router");

type Item = { state: unknown; hash: string };

/** ページの状態は複製して保存し、前後の移動で両方のイベントを発生させる。 */
function browser(hash: string, writable = true, later?: (() => void)[]) {
	const pages: Item[] = [{ state: { unrelated: "値" }, hash }];
	const location = { hash };
	let index = 0;
	const events = new Map<string, Set<() => void>>();

	/** 実際のブラウザと同様に popstate の後に hashchange も通知する。 */
	function send(): void {
		location.hash = pages[index].hash;

		for (const event of ["popstate", "hashchange"]) {
			for (const receive of events.get(event) ?? []) {
				receive();
			}
		}
	}
	/** アドレス欄から直接開いたリンクを再現する。 */
	function visit(hash: string): void {
		pages.splice(++index, pages.length, { hash, state: null });
		send();
	}
	const history = {
		/** 現在位置の状態を返す。 */
		get state(): unknown {
			return pages[index].state;
		},
		/** 今の位置の情報だけを変更する。 */
		replaceState(data: unknown, title: string, path: string): void {
			if (!writable) {
				throw new Error("履歴への書き込みは許可されていません");
			}

			assert.equal(title, "");
			pages[index] = { hash: path, state: structuredClone(data) };
			location.hash = path;
		},
		/** この位置から先の履歴を捨てて末尾に追加する。 */
		pushState(data: unknown, title: string, path: string): void {
			if (!writable) {
				throw new Error("履歴への書き込みは許可されていません");
			}

			pages.splice(++index);
			this.replaceState(data, title, path);
		},
		/** 範囲外への移動を失敗として扱う。 */
		go(delta: number): void {
			assert.ok(index + delta >= 0 && index + delta < pages.length);
			const move = () => {
				index += delta;
				send();
			};

			// 実際のブラウザは後で移動する。later があれば呼び出し側が進める。
			if (later) {
				later.push(move);
			} else {
				move();
			}
		},
	};
	const env = {
		location,
		history,
		/** 受信する関数を登録する。 */
		addEventListener(name: string, listener: () => void): void {
			if (!events.has(name)) {
				events.set(name, new Set());
			}

			events.get(name)!.add(listener);
		},
		/** 受信する関数を解除する。 */
		removeEventListener(name: string, listener: () => void): void {
			events.get(name)?.delete(listener);
		},
	};

	Object.assign(globalThis, env);
	/** テスト間でイベントを残さない。 */
	function close(): void {
		render(jsx("view", {}));

		for (const name of Object.keys(env)) {
			Reflect.deleteProperty(globalThis, name);
		}

		for (const listeners of events.values()) {
			assert.equal(listeners.size, 0);
		}
	}
	return { close, pages, location, history, visit };
}

/** 最初の画面の状態が戻ったときに失われていないか調べる。 */
function Page() {
	const n = state(0);

	return jsx("button", { children: n.value, onPress: () => { n.value++; } });
}

/** 画面の移動を記録し、同じ通知が二度来ていないことを確かめる。 */
function app(changes: NavigationSnapshot[], history = true) {
	return jsx(Router, {
		children: ["/", "/edit", "/books/:id", "/info"]
			.map((path) => jsx(Screen, { path, component: Page })),
		history,
		onChange: (data: NavigationSnapshot) => changes.push(data),
	});
}

test("ブラウザの移動、モーダルからの一括復帰、更新後の履歴と購読解除", (t) => {
	const web = browser("");

	t.after(web.close);
	const changes: NavigationSnapshot[] = [];

	render(app(changes));
	assert.equal(web.location.hash, "#/");
	const home = host.find((node) => node.tag === "button");

	host.emit(home.id, "click");
	router.push("/books/:id", { id: "海" });
	router.present("/edit");
	router.push("/info");
	assert.equal(web.pages.length, 4);
	assert.equal(changes.length, 4);
	assert.ok(router.dismiss());
	assert.equal(web.location.hash, "#/books/%E6%B5%B7");
	assert.equal(changes.length, 5);
	web.history.go(-1);
	assert.equal(router.current, "/");
	assert.equal(router.back(), false);
	assert.match(host.dump(), /"1"/);
	web.history.go(1);
	assert.equal(router.current, "/books/%E6%B5%B7");
	router.replace("/info");
	assert.equal(web.pages.length, 4);
	assert.equal((web.history.state as Record<string, string>).unrelated, "値");
	render(jsx("view", {}));
	render(app(changes));
	assert.equal(router.current, "/info");
	assert.equal(router.snapshot().tabs[0].stack.length, 2);
	assert.equal(router.back(), true);
	assert.equal(web.location.hash, "#/");
});

test("リンクから直接入ったページでは外へ戻らず、手動のハッシュ変更を反映する", (t) => {
	const web = browser("#/books/12");

	t.after(web.close);
	render(app([]));
	assert.equal(router.current, "/books/12");
	assert.equal(router.back(), false);
	web.visit("#/edit");
	assert.equal(router.current, "/edit");
	web.visit("#/bogus");
	assert.equal(web.location.hash, "#/edit");
	assert.equal(router.current, "/edit");
	web.history.go(-2);
	assert.equal(router.current, "/books/12");
});

test("履歴を無効にした場合もアプリ内で戻ることができる", (t) => {
	const web = browser("#/info");

	t.after(web.close);
	render(app([], false));
	assert.equal(router.current, "/");
	router.push("/edit");
	assert.equal(web.location.hash, "#/info");
	assert.equal(router.back(), true);
	assert.equal(router.current, "/");
});

test("履歴に書き込めない環境では画面だけを移動する", (t) => {
	const web = browser("", false);

	t.after(web.close);
	render(app([]));
	router.push("/info");
	assert.equal(router.current, "/info");
	assert.equal(router.back(), true);
	assert.equal(router.current, "/");
	assert.equal(web.pages.length, 1);
});

test("戻り終わる前の移動は、popstate の後に順番どおり行う", (t) => {
	const later: (() => void)[] = [];
	const web = browser("", true, later);

	t.after(web.close);
	render(app([]));
	router.push("/info");
	router.push("/edit");
	assert.equal(router.back(), true);
	router.push("/books/:id", { id: "1" });
	assert.equal(web.pages.length, 3);
	later.shift()!();
	assert.equal(router.current, "/books/1");
	assert.equal(web.location.hash, "#/books/1");
	assert.equal(router.snapshot().tabs[0].stack.length, 3);

	// popToTop の直後の push と、続けて呼んだ back も失わない。
	router.popToTop();
	router.push("/edit");
	router.back();
	router.push("/info");

	while (later.length) {
		later.shift()!();
	}

	assert.equal(router.current, "/info");
	assert.equal(web.location.hash, "#/info");
	assert.equal(router.snapshot().tabs[0].stack.length, 2);
});
