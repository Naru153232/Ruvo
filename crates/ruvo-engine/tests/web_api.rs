//! ブラウザ標準の機能の代わりを、QuickJS の上で動かして確かめる。
//!
//! 期待する値は、Node.js 自身の結果か、仕様にある試験用の値。

mod common;

use common::{App, Record};
use ruvo_compiler::Compiler;
use ruvo_js_quickjs::QuickJsEngine;
use ruvo_platform::{HttpResponse, ServiceReply};

/// `body` を実行し、`show(値)` で渡した値を画面に出すアプリを動かす。
fn start(body: &str) -> App<QuickJsEngine> {
	start_with(body, false)
}

/// `allowHttp` の値を選んで [`start`] と同じアプリを動かす。
fn start_with(body: &str, allow_http: bool) -> App<QuickJsEngine> {
	let source = format!(
		"import {{ state }} from \"ruvo\";\n\
		 import {{ createHash, createHmac }} from \"node:crypto\";\n\
		 import {{ Buffer }} from \"node:buffer\";\n\
		 import http from \"node:http\";\n\
		 import https from \"node:https\";\n\
		 import {{ Network }} from \"ruvo/network\";\n\
		 const shown = state(\"\");\n\
		 const show = (value) => {{ shown.value = typeof value === \"string\" ? value : JSON.stringify(value); }};\n\
		 void [createHash, createHmac, Buffer, Network, http, https];\n\
		 async function run() {{ {body} }}\n\
		 run().catch((error) => show(`${{error.name}}: ${{error.message}}`));\n\
		 export default function App() {{ return <text>{{shown.value}}</text>; }}\n"
	);
	let root = tempfile::tempdir().unwrap();
	let record = Record {
		network: true,
		..Record::default()
	};
	let mut app = App::with_record(QuickJsEngine::new().unwrap(), None, record);

	std::fs::write(root.path().join("App.tsx"), source).unwrap();

	let output = Compiler::new(root.path(), "App.tsx")
		.with_allow_http(allow_http)
		.build_all()
		.unwrap();

	app.engine.apply_update(output.into_update(1));
	app
}

/// 通信のない処理の結果を確かめる。
fn check(body: &str, expected: &str) {
	let mut app = start(body);

	assert_eq!(app.texts().join(""), expected, "{:?}", app.errors());
}

/// 待っている通信に応答する。
fn answer(app: &mut App<QuickJsEngine>, status: u16, headers: &[(&str, &str)], body: &[u8]) {
	let token = *app.record.borrow().services.last().unwrap();
	let headers = headers
		.iter()
		.map(|(name, value)| (name.to_string(), value.to_string()));
	let response = HttpResponse::new(status, headers, body.to_vec())
		.ok()
		.unwrap();

	app.engine
		.complete_service(token, Ok(ServiceReply::Http(response)));
}

/// URL の解釈は標準に合わせる。
#[test]
fn parses_urls() {
	check(
		"const u = new URL(\"../b/./c d?q=1 2#f\", \"HTTPS://User@日本語.JP:443/a/x/y\"); show([u.href, u.origin, [...new URLSearchParams(\"a=1&b=%2B\")]]);",
		r##"["https://User@xn--wgv71a119e.jp/a/b/c%20d?q=1%202#f","https://xn--wgv71a119e.jp",[["a","1"],["b","+"]]]"##,
	);
	check("new URL(\"https://a b.com\");", "TypeError: Invalid URL");
}

/// 文字とバイト列、Base64 を変換する。
#[test]
fn converts_text() {
	check(
		"const bytes = new TextEncoder().encode(\"é😀\"); show([[...bytes], new TextDecoder().decode(bytes), new TextDecoder().decode(new Uint8Array([0xe2, 0x82, 65])), btoa(\"\\xff\"), atob(\"YQ\"), Buffer.from(\"é\").toString(\"hex\")]);",
		r#"[[195,169,240,159,152,128],"é😀","�A","/w==","a","c3a9"]"#,
	);
}

/// 要約は、公開されている試験用の値と一致する。
#[test]
fn hashes_match_test_vectors() {
	check(
		"show([\"md5\", \"sha1\", \"sha256\"].map((name) => createHash(name).update(\"abc\").digest(\"hex\")));",
		r#"["900150983cd24fb0d6963f7d28e17f72","a9993e364706816aba3e25717850c26c9cd0d89d","ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"]"#,
	);
	check(
		"const key = new Uint8Array(20).fill(11); show(createHmac(\"sha256\", key).update(\"Hi There\").digest(\"hex\"));",
		"b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
	);
	check(
		"const sum = await crypto.subtle.digest(\"SHA-512\", new Uint8Array(0)); show(Buffer.from(sum).toString(\"hex\").slice(0, 32));",
		"cf83e1357eefb8bdf1542850d66d8007",
	);
}

/// 乱数は RFC 8439 の ChaCha20 と同じ並びを使い、起動ごとに違う元から始める。
#[test]
fn random_values_follow_chacha20() {
	let body = "show(Buffer.from(crypto.getRandomValues(new Uint8Array(16))).toString(\"hex\"));";
	let first = start(body).texts().join("");
	let second = start(body).texts().join("");

	assert_eq!(first.len(), 32);
	assert_ne!(first, second);

	// RFC 8439 の A.1 の 2 番目の値。カウンター 0 は次の鍵に使うので、1 から取り出す。
	check(
		"globalThis.__ruvoHost.entropy(JSON.stringify(Array(8).fill(0))); show(Buffer.from(crypto.getRandomValues(new Uint8Array(16))).toString(\"hex\"));",
		"9f07e7be5551387a98ba977c732d080d",
	);
}

/// 本文と応答をバイト列のまま受け渡す。
#[test]
fn fetch_keeps_binary_bodies() {
	let mut app = start(
		"const r = await fetch(\"https://example.com/a#b\", { method: \"POST\", headers: { \"X-A\": \"1\", Cookie: \"c\" }, body: new Uint8Array([0, 255]) }); show([r.ok, r.status, r.headers.get(\"X-B\"), [...new Uint8Array(await r.arrayBuffer())]]);",
	);

	{
		let record = app.record.borrow();
		let request = &record.fetches[0];

		assert_eq!(request.method, "POST");
		assert_eq!(request.url, "https://example.com/a");
		assert_eq!(request.headers, [("x-a".to_owned(), "1".to_owned())]);
		assert_eq!(request.body.as_deref(), Some(&[0, 255][..]));
	}

	answer(&mut app, 404, &[("x-b", "2")], &[128, 0, 254]);
	assert_eq!(app.texts().join(""), r#"[false,404,"2",[128,0,254]]"#);
}

/// 転送をたどり、別の宛先には認証用の値を渡さない。
#[test]
fn fetch_follows_redirects_without_credentials() {
	let mut app = start(
		"const r = await fetch(\"https://example.com/a\", { method: \"POST\", headers: { Authorization: \"dummy\" }, body: \"x\" }); show([r.redirected, r.url, await r.text()]);",
	);

	answer(&mut app, 302, &[("location", "/b")], b"");
	answer(&mut app, 307, &[("location", "https://example.org/c")], b"");
	answer(&mut app, 200, &[], b"ok");
	assert_eq!(
		app.texts().join(""),
		r#"[true,"https://example.org/c","ok"]"#
	);

	let record = app.record.borrow();
	let sent: Vec<_> = record
		.fetches
		.iter()
		.map(|request| {
			let has_key = request
				.headers
				.iter()
				.any(|(name, _)| name == "authorization");

			(request.method.as_str(), request.url.as_str(), has_key)
		})
		.collect();

	assert_eq!(
		sent,
		[
			("POST", "https://example.com/a", true),
			("GET", "https://example.com/b", true),
			("GET", "https://example.org/c", false),
		]
	);
}

/// 平文の宛先は、最初の依頼でも転送でも断る。
#[test]
fn fetch_refuses_plain_http() {
	let mut app = start("await fetch(\"https://example.com/a\");");
	let mut direct = start("await fetch(\"http://example.com/a\");");

	assert!(direct.texts().join("").contains("fetch failed"));
	assert!(direct.record.borrow().services.is_empty());
	answer(&mut app, 301, &[("location", "http://example.com/a")], b"");
	assert!(app.texts().join("").contains("fetch failed"));
	assert_eq!(app.record.borrow().services.len(), 1);
}

/// 設定で許したアプリは、`fetch`、`Network`、Node.js の `http` のどれでも平文の宛先に送れる。
#[test]
fn allowed_apps_use_plain_http() {
	let mut app = start_with(
		"const r = await fetch(\"http://192.168.0.2:8080/a\"); show(await r.text());",
		true,
	);

	answer(&mut app, 200, &[], b"ok");
	assert_eq!(app.texts().join(""), "ok");
	assert_eq!(
		app.record.borrow().fetches[0].url,
		"http://192.168.0.2:8080/a"
	);

	let app = start_with("Network.request(\"http://localhost/a\");", true);

	assert_eq!(app.record.borrow().services.len(), 1);

	let app = start_with(
		"http.get({ host: \"a.test\" }); https.get({ host: \"b.test\" });",
		true,
	);
	let record = app.record.borrow();
	let urls: Vec<_> = record.fetches.iter().map(|item| &item.url).collect();

	assert_eq!(urls, ["http://a.test/", "https://b.test/"]);
}

/// 中止はホストにも伝える。
#[test]
fn aborts_fetch() {
	let mut app = start(
		"const c = new AbortController(); setTimeout(() => {}, 0); const p = fetch(\"https://example.com/a\", { signal: c.signal }); await null; await null; await null; await null; await null; await null; await null; await null; c.abort(); await p;",
	);

	assert!(app.texts().join("").starts_with("AbortError"));
	assert_eq!(
		app.record.borrow().services,
		app.record.borrow().cancelled_services
	);
}

/// `ruvo/network` は、これまでどおり転送と UTF-8 でない本文を断る。
#[test]
fn text_requests_stay_strict() {
	let body = "show((await Network.request(\"https://example.com/a\")).body);";
	let mut texts = start(body);
	let mut moved = start(body);
	let mut binary = start(body);

	answer(&mut texts, 200, &[], "\u{feff}あ".as_bytes());
	answer(&mut moved, 302, &[("location", "/b")], b"");
	answer(&mut binary, 200, &[], &[255]);
	assert_eq!(texts.texts().join(""), "あ");
	assert!(moved.texts().join("").starts_with("DeviceError"));
	assert!(binary.texts().join("").starts_with("DeviceError"));
}
