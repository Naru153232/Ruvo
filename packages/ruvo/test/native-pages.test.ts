// WebView、PdfView、MapView、プレビュー、Apple でサインインの、ホストとのやり取りを確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { DocumentSource } from "ruvo/document-data";
import type { WebViewHandle } from "ruvo/web-view";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
const { AppleSignInButton, signInWithApple } = await import("ruvo/apple-sign-in");
const { render } = await import("ruvo");
const { readDocument, remoteAddress } = await import("ruvo/document-data");
const { jsx } = await import("ruvo/jsx-runtime");
const { isMapAvailable, MapView } = await import("ruvo/map");
const { isPdfAvailable, PdfView } = await import("ruvo/pdf-view");
const { pdfAddress } = await import("ruvo/pdf-view-web");
const { previewFile } = await import("ruvo/preview");
const { isWebViewAvailable, WebView } = await import("ruvo/web-view");
const { sandbox, withBridge } = await import("ruvo/web-view-web");

const MODULES = ["webView", "map", "pdf", "quickLook", "appleSignIn"];

/** 依頼を記録し、`answer` の値を返すようにして、画面を描く。 */
function start(view: () => unknown, answer: (op: any[]) => unknown = () => null) {
	const calls: any[][] = [];

	engine.hostInfo = { name: "ios", native: MODULES, files: true };
	engine.commit = (ops: any[][]) => {
		const rest = ops.filter(([kind]) => kind !== "service" && kind !== "storage");

		for (const op of ops) {
			if (rest.includes(op) || op[2] === "cancel") {
				continue;
			}

			calls.push(op);
			const value = answer(op);

			queueMicrotask(() => engine.deviceResult?.({ id: op[1], value }));
		}

		if (rest.length > 0) {
			commit(rest);
		}
	};
	render(jsx(view as any, {}));
	return calls;
}

/** 重ねる部品に渡した値を読む。 */
function shown() {
	return JSON.parse(host.find((node) => node.tag === "native").props.data as string);
}

/** ホストからのイベントを届ける。 */
function emit(module: string, name: string, data: unknown) {
	host.emit(0, "native", { module, name: `v${shown().instance}_${name}`, data });
}

/** Promise とその後の描画が進むのを待つ。 */
const settle = () => new Promise((resolve) => setTimeout(resolve, 5));

test("WebView は操作、行き先の確認、ページからの値を受け渡す", async () => {
	const seen: unknown[] = [];
	let handle: WebViewHandle | undefined;
	const calls = start(() => jsx(WebView, {
		src: "https://example.com/",
		allowedHosts: ["example.com"],
		allowsLink: (url: string) => url.endsWith("/ok"),
		onReady: (next: WebViewHandle) => (handle = next),
		onMessage: (event: unknown) => seen.push(event),
		onError: (error: any) => seen.push(error.code),
	}), (op) => op[4] === "evaluate" ? "3" : null);
	const { props } = shown();

	assert.equal(isWebViewAvailable(), true);
	assert.deepEqual(
		[props.src, props.html, props.allowedHosts, props.asks],
		["https://example.com/", null, ["example.com"], true],
	);
	await settle();
	emit("webView", "ready", true);
	handle!.goBack();
	assert.equal(await handle!.evaluate("1 + 2"), 3);
	emit("webView", "link", { token: 1, url: "https://example.com/ok" });
	emit("webView", "link", { token: 2, url: "https://example.com/no" });
	await settle();
	assert.deepEqual(calls.map((op) => [op[4], JSON.parse(op[5])]), [
		["goBack", { view: props.view }],
		["evaluate", { view: props.view, code: "1 + 2" }],
		["decide", { view: props.view, token: 1, allow: true }],
		["decide", { view: props.view, token: 2, allow: false }],
	]);

	// 形の違う値は捨てる。
	emit("webView", "message", { data: "{", origin: "https://example.com" });
	emit("webView", "message", { data: "{\"a\":1}", origin: "null" });
	emit("webView", "error", "denied");
	assert.deepEqual(seen, [{ data: { a: 1 }, origin: "" }, "denied"]);
});

test("WebView は http と https 以外の URL を開かず、使えない環境では fallback を出す", async () => {
	const errors: string[] = [];
	start(() => jsx(WebView, {
		src: "file:///etc/passwd", onError: (error: any) => errors.push(error.code),
	}));

	await settle();
	assert.deepEqual(errors, ["invalid"]);
	assert.ok(!host.dump().includes("<native"));

	start(() => {
		engine.hostInfo.native = [];
		return jsx(WebView, { src: "https://example.com", fallback: jsx("text", { children: "なし" }) });
	});

	assert.ok(host.dump().includes("なし"));
	assert.equal(isWebViewAvailable(), false);
});

test("OS の重ね表示がなくても地図はタイルを利用でき、PDF は利用できない", () => {
	start(() => jsx("view", {}));
	engine.hostInfo.native = [];

	assert.equal(isPdfAvailable(), false);
	assert.equal(isMapAvailable(), true);
	assert.equal(isMapAvailable("openstreetmap"), true);
	assert.equal(isMapAvailable({ google: "" }), false);
	assert.equal(isMapAvailable({ tiles: "", attribution: "テスト" }), false);
});

test("PdfView は素材の中身を預けてから表示し、URL はそのまま渡す", async () => {
	const pages: number[] = [];
	const calls = start(() => jsx(PdfView, {
		src: "ruvo-asset:src/guide.pdf", page: 2.7, onPageChange: (page: number) => pages.push(page),
	}), (op) => op[2] === "readAsset" ? "JVBERg==" : null);

	assert.ok(!host.dump().includes("<native"));
	await settle();
	const { props } = shown();
	const store = calls.find((op) => op[4] === "store")!;

	assert.deepEqual(JSON.parse(store[5]), { document: props.document, data: "JVBERg==" });
	assert.deepEqual([props.url, props.page, props.scale], [null, 2, null]);
	emit("pdf", "pageChange", 3);
	assert.deepEqual(pages, [3]);

	start(() => jsx(PdfView, { src: "https://example.com/a.pdf", scale: 2 }));

	assert.equal(shown().props.url, "https://example.com/a.pdf");
	assert.equal(shown().props.scale, 2);
});

test("PdfView は URL への切り替えで解放した番号を、同じ配列に戻っても送らない", async () => {
	const local = { data: new Uint8Array([37, 80, 68, 70]) };
	let src: DocumentSource = local;

	/** 同じ部品のまま中身だけを切り替える。 */
	const Screen = () => jsx(PdfView, { src });
	const calls = start(Screen);

	await settle();
	const first = shown().props.document;

	src = "https://example.invalid/other.pdf";
	render(jsx(Screen, {}));
	await settle();
	assert.equal(shown().props.document, null);
	assert.deepEqual(calls.filter((op) => op[4] === "release").map((op) => JSON.parse(op[5])), [
		{ document: first },
	]);

	src = local;
	render(jsx(Screen, {}));
	assert.ok(!host.dump().includes("<native"));
	await settle();
	assert.notEqual(shown().props.document, first);
	assert.equal(calls.filter((op) => op[4] === "store").length, 2);
	render(null);
	await settle();
	assert.equal(calls.filter((op) => op[4] === "release").length, 2);
});

test("プレビューを読み取りの完了直後に取り消したら、表示依頼を送らない", async () => {
	let request!: ReturnType<typeof previewFile>;
	const calls = start(() => jsx("button", {
		onPress: () => {
			request = previewFile({ data: new Uint8Array([65]), name: "a.txt" });
		},
	}));

	host.emit(host.root!.id, "click");
	// 表示操作と配列の読み取りが開始されるまで、一段ずつ進める。
	await Promise.resolve();
	await Promise.resolve();
	request.cancel();
	await assert.rejects(request, { code: "cancelled" });
	await settle();
	assert.deepEqual(calls, []);
});

test("ファイルの指定を検査する", async () => {
	start(() => jsx("view", {}), (op) => op[0] === "storage" ? "QQ==" : null);
	assert.deepEqual(await readDocument({ file: "a.pdf" }), { name: "a.pdf", data: "QQ==" });
	assert.deepEqual(
		await readDocument({ data: new Uint8Array([65]), name: "b.txt" }), { name: "b.txt", data: "QQ==" },
	);
	await assert.rejects(readDocument({ file: "../a" }), { code: "invalid" });
	await assert.rejects(readDocument("/etc/passwd"), { code: "invalid" });
	await assert.rejects(
		readDocument({ data: new Uint8Array(8 * 1024 * 1024 + 1) }), { code: "too_large" },
	);
	assert.equal(remoteAddress("ruvo-asset:a.pdf"), null);
	assert.equal(remoteAddress("javascript:alert(1)"), null);
});

test("MapView は範囲の外の座標を除く", () => {
	const pressed: unknown[] = [];
	start(() => jsx(MapView, {
		center: { latitude: 35, longitude: 139 },
		region: { latitude: 0, longitude: 0, latitudeDelta: 0, longitudeDelta: 1 },
		zoom: 99,
		markers: [
			{ id: "a", latitude: 35, longitude: 139 },
			{ id: "b", latitude: Number.NaN, longitude: 0 },
			{ id: "c", latitude: 0, longitude: 181 },
		],
		polylines: [{ points: [{ latitude: 0, longitude: 0 }] }],
		onMarkerPress: (id: string) => pressed.push(id),
	}));
	const { props } = shown();

	assert.equal(props.region, null);
	assert.deepEqual(props.camera, { latitude: 35, longitude: 139, zoom: 20 });
	assert.deepEqual(props.markers.map((item: any) => item.id), ["a"]);
	assert.deepEqual(props.polylines, []);
	emit("map", "markerPress", "a");
	assert.deepEqual(pressed, ["a"]);
});

test("プレビューとサインインは押下の中だけで開く", async () => {
	const results: unknown[] = [];
	const calls = start(() => jsx("view", {
		children: [
			jsx("button", {
				onPress: () => previewFile({ data: new Uint8Array([65]), name: "a.txt" })
					.then(() => results.push("閉じた")),
			}),
			jsx(AppleSignInButton, {
				scopes: ["email"], onError: (error: any) => results.push(error.code),
			}),
		],
	}));

	await assert.rejects(signInWithApple(), { code: "denied" });
	host.emit(host.find((node) => node.tag === "button").id, "click");
	await settle();
	assert.deepEqual(JSON.parse(calls[0]![5]), { name: "a.txt", title: "a.txt", data: "QQ==" });
	emit("appleSignIn", "error", "cancelled");
	assert.deepEqual(results, ["閉じた", "cancelled"]);
	assert.deepEqual(shown().props.scopes, ["email"]);
});

test("Web 版は sandbox を外せない組み合わせにし、送り口を DOCTYPE の後に入れる", () => {
	assert.ok(!sandbox(null, "https://app.test").includes("same-origin"));
	assert.ok(!sandbox("https://app.test", "https://app.test").includes("same-origin"));
	assert.ok(sandbox("https://other.test", "https://app.test").includes("allow-same-origin"));
	assert.ok(!sandbox("https://other.test", "https://app.test").includes("top-navigation"));
	assert.ok(withBridge("<!DOCTYPE html><p>").startsWith("<!DOCTYPE html><script>"));
	assert.ok(withBridge("<p>").startsWith("<script>"));
	assert.equal(pdfAddress({ url: "https://a.test/x.pdf#y", page: 3, scale: 1.5 }),
		"https://a.test/x.pdf#page=3&zoom=150");
});
