// 画面の履歴、リンク、モーダル、型付きパラメータを SDK 単体で確認する。
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import type { Route } from "ruvo/router";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, state, useEffect, batch } = await import("ruvo");
const { jsx, Fragment } = await import("ruvo/jsx-runtime");
const { router, Router, Screen } = await import("ruvo/router");
const { linkPath } = await import("ruvo/routes");
const closed: string[] = [];

/** 表示状態と引数を記録し、画面固有のカウントを持つ。 */
function Page({ path, params, query, active }: Route) {
	const count = state(0);

	useEffect(() => () => { closed.push(path); }, []);
	return jsx("button", {
		onPress: () => { count.value++; },
		children: [active ? "+" : "-", params.id ?? path, query.title, count.value],
	});
}

/** テスト用の構成。可変の経路より固定の経路をあえて後に置く。 */
function app(initialPath = "/") {
	const paths = ["/", "/books/:id", "/books/new", "/edit", "/notes", "/help"];

	return jsx(Router, {
		initialPath,
		linkPrefixes: ["ruvo://library", "https://books.example/app"],
		children: jsx(Fragment, {
			children: [false, paths.map((path) => jsx(Screen, { path, component: Page }))],
		}),
	});
}

/** 見えている画面が必ず一つだけであることも確認する。 */
function visible() {
	const pages = host.root!.children.filter((node) => !node.props["aria-hidden"]);

	assert.equal(pages.length, 1);
	return pages[0].children[0];
}

afterEach(() => {
	render(jsx("view", {}));
	closed.length = 0;
});

test("戻る合図は履歴のあるタブの最前面だけに付け、タブ変更と閉じる操作で外す", () => {
	render(app());
	/** 先頭のときは一件も指定せず、戻れるときは表示中の画面を一件だけ指定する。 */
	function check(enabled: boolean) {
		const pages = host.root!.children.filter((node) => node.props.ruvoBack === true);

		assert.equal(pages.length, enabled ? 1 : 0);

		if (enabled) {
			assert.equal(pages[0].children[0].id, visible().id);
		}
	}
	check(false);
	router.push("/edit");
	check(true);
	router.present("/help");
	check(true);
	router.dismiss();
	check(true);
	router.select("/notes");
	check(false);
	router.select("/");
	check(true);
	router.back();
	check(false);
});

test("正しい引数を一つの区間として扱い、同じパスの画面も別々に保つ", () => {
	render(app());
	const home = visible();

	host.emit(home.id, "click");
	router.push("/books/:id", { id: "春/夜 #?" });
	const first = visible();

	assert.equal(router.current, "/books/%E6%98%A5%2F%E5%A4%9C%20%23%3F");
	assert.match(host.dump(first), /春\/夜 #\?/);
	router.push("/books/:id", { id: "春/夜 #?" });
	assert.notEqual(first.id, visible().id);
	assert.equal(router.back(), true);
	assert.equal(first.id, visible().id);
	router.replace("/edit");
	assert.equal(closed.length, 2);
	assert.equal(router.back(), true);
	assert.equal(home.id, visible().id);
	assert.match(host.dump(visible()), /"1"/);
	assert.equal(router.back(), false);
});

test("一度の操作で複数回進んでも、タブごとの履歴と画面状態が残る", () => {
	render(app());
	batch(() => {
		router.push("/books/:id", { id: "a" });
		router.select("/notes");
		router.push("/edit");
	});
	const editor = visible().id;

	host.emit(editor, "click");
	router.select("/");
	assert.equal(router.current, "/books/a");
	router.select("/notes");
	assert.equal(router.current, "/edit");
	assert.equal(editor, visible().id);
	assert.match(host.dump(visible()), /"1"/);
	assert.equal(router.snapshot().tabs.length, 2);
	assert.deepEqual(closed, []);
});

test("GoBack は一画面、Escape は重なったモーダルを一つずつ閉じる", () => {
	render(app());
	const key = (key: string) => host.emit(visible().id, "keydown", { key });

	assert.equal(key("GoBack"), undefined);
	router.present("/edit");
	router.push("/help");
	router.present("/notes");
	router.replace("/books/new");
	assert.equal(key("Escape"), true);
	assert.equal(router.current, "/help");
	assert.equal(key("GoBack"), true);
	assert.equal(router.current, "/edit");
	assert.equal(router.dismiss(), true);
	assert.equal(router.current, "/");
	assert.equal(router.dismiss(), false);
	assert.equal(key("Escape"), undefined);
});

test("リンクの境界、固定パスの優先、クエリと不正な外部入力の拒否", () => {
	render(app());
	assert.ok(router.open("ruvo://library/books/new"));
	assert.match(host.dump(visible()), /"\/books\/new"/);
	assert.ok(router.open("https://books.example/app/#/books/42?title=Blue+Sea"));
	assert.match(host.dump(visible()), /"42""Blue Sea"/);
	const before = router.snapshot();

	for (const path of [
		"//books/3", "/books/../edit", "/books/%2E", "/books/%00", "/books/%ZZ",
		"/books/%5C", "/books/", "/other", "https://books.example/apps/edit",
		"ruvo://library.example/edit", "https://other.example/app/notes",
	]) {
		assert.equal(router.open(path), false, path);
	}

	assert.deepEqual(router.snapshot(), before);
	assert.throws(() => router.push("/missing"), RangeError);
	assert.equal(router.open("#/notes"), true);
});

test("OS から届くリンクの末尾の /、# 以降、パスのないクエリを読める", () => {
	const prefixes = ["https://books.example", "ruvo://library"];
	const cases: [string, string][] = [
		["https://books.example/books/3/", "/books/3"],
		["https://books.example/books/3/?a=1#top", "/books/3?a=1"],
		["https://books.example/books/3#section", "/books/3"],
		["https://books.example?x=1", "/?x=1"],
		["https://books.example#top", "/"],
		["https://books.example/", "/"],
		["https://books.example/#/books/3/", "/books/3"],
		["ruvo://library#/notes", "/notes"],
		["ruvo://library/books/3//", "/books/3/"],
	];

	for (const [url, path] of cases) {
		assert.equal(linkPath(url, prefixes), path, url);
	}

	assert.equal(linkPath("https://books.example.evil/books/3", prefixes), undefined);
});

test("履歴を JSON 経由で復元し、不正な履歴は一部も採用しない", () => {
	render(app());
	router.present("/edit");
	router.select("/notes");
	router.push("/books/:id", { id: "海" });
	const saved = JSON.stringify(router.snapshot());

	render(jsx("text", { children: "終了" }));
	assert.equal(router.current, undefined);
	assert.equal(router.open("/help"), false);
	assert.equal(router.back(), false);
	assert.throws(() => router.push("/edit"));
	render(app());
	assert.equal(router.restore(JSON.parse(saved)), true);
	assert.equal(router.current, "/books/%E6%B5%B7");
	const bad = router.snapshot();

	bad.tabs[0].stack[0].modal = true;

	for (const invalid of [
		null, undefined, bad, { ...bad, tabs: [] }, { ...bad, version: 2 },
		{ ...bad, selected: 1.5 }, { ...bad, tabs: [bad.tabs[1], bad.tabs[1]] },
		{ ...bad, tabs: [{ name: "/", stack: Array(129).fill({ path: "/", modal: false }) }] },
	]) {
		assert.equal(router.restore(invalid), false);
	}

	assert.equal(JSON.stringify(router.snapshot()), saved);
	router.select("/");
	assert.equal(router.dismiss(), true);
	assert.equal(router.current, "/");
});

test("登録を取り除いたら初期画面へ戻り、重複と壊れた宣言は診断する", () => {
	render(app("/notes"));
	router.push("/edit");
	render(jsx(Router, { children: jsx(Screen, { path: "/", component: Page }) }));
	assert.equal(router.current, "/");

	for (const children of [
		jsx("view", {}), [], jsx(Screen, { path: "/:x/:x", component: Page }),
		["/:a", "/:b"].map((path) => jsx(Screen, { path, component: Page })),
	]) {
		assert.throws(() => render(jsx(Router, { children })));
	}

	assert.equal(router.current, "/");
});

test("型がない呼び出し元でもパラメータの誤りを拒否する", () => {
	render(app());
	// @ts-expect-error キー id が必要。
	assert.throws(() => router.push("/books/:id"));
	// @ts-expect-error パスにないキーは渡せない。
	assert.throws(() => router.push("/books/:id", { name: "a" }));
	// @ts-expect-error パラメータは文字列。
	assert.throws(() => router.select("/books/:id", { id: 1 }));
	// @ts-expect-error 固定のパスには追加の引数はない。
	assert.throws(() => router.present("/notes", { id: "a" }));
	assert.equal(router.current, "/");
});

test("Router を別の View で囲んでも、子が処理しなかった戻るキーだけを受け取る", () => {
	let own = true;
	const tree = jsx("view", {
		children: app(),
		onKeyDown: (event: { preventDefault(): void }) => {
			if (own) {
				event.preventDefault();
			}
		},
	});

	render(tree);
	router.push("/edit");
	assert.equal(host.emit(host.root!.id, "keydown", { key: "GoBack" }), true);
	assert.equal(router.current, "/edit");
	own = false;
	assert.equal(host.emit(host.root!.id, "keydown", { key: "GoBack" }), true);
	assert.equal(router.current, "/");
	router.push("/notes");
	assert.equal(host.emit(0, "keydown", { key: "GoBack" }), true);
	assert.equal(router.current, "/");
});

test("直接リンクから先頭を置き換えても、同じタブを重複して作らない", () => {
	render(app("/books/42"));
	router.replace("/");
	const home = visible().id;

	router.select("/notes");
	router.select("/");
	assert.equal(router.snapshot().tabs.length, 2);
	assert.equal(visible().id, home);
});

test("画面の最初の useEffect から、ほかの画面に遷移できる", () => {
	/** 表示したらすぐに移動する。 */
	function Redirect() {
		useEffect(() => router.replace("/home"), []);
		return null;
	}
	render(jsx(Router, {
		children: [
			jsx(Screen, { path: "/", component: Redirect }),
			jsx(Screen, { path: "/home", component: Page }),
		],
	}));
	assert.equal(router.current, "/home");
});

test("タブの開始パスへの push とリンクは、画面を積まずにタブを切り替える", async () => {
	const { BottomTabs } = await import("ruvo/bottom-tabs");

	render(jsx(BottomTabs, {
		items: [{ value: "/", label: "a" }, { value: "/notes", label: "b" }],
		children: app(),
	}));
	router.push("/edit");
	router.push("/notes");
	assert.equal(router.tab, "/notes");
	assert.equal(router.canGoBack, false);
	assert.equal(router.open("ruvo://library/"), true);
	assert.equal(router.tab, "/");
	assert.equal(router.current, "/");
});

test("起動時のリンクがタブの開始パスなら、そのタブを選ぶ", async () => {
	const { BottomTabs } = await import("ruvo/bottom-tabs");
	const { runtime } = await import("ruvo/runtime");

	runtime.link = "ruvo://library/notes";
	render(jsx(BottomTabs, {
		items: [{ value: "/", label: "a" }, { value: "/notes", label: "b" }],
		children: app(),
	}));
	assert.equal(router.tab, "/notes");
	assert.equal(router.current, "/notes");
});
