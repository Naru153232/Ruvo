# npm ライブラリ

画面を持たない npm ライブラリ (日付、検証、状態、計算など) は、入れて import するだけで使えます。OS ごとのリンク作業や設定はありません。

```sh
npm install date-fns
```

```ts
import { format } from "date-fns";
```

ES モジュールと CommonJS の両方を読み込みます。

## React Native、React、Solid、Expo 向けのパッケージ

JavaScript だけで書かれた部品は、入れて import するだけで使えます。ネイティブコードを含むものは使えません。

- `react`、`preact`、`solid-js`、`solid-js/store`、`react-native` などの import は、Ruvo が用意した同じ名前の機能に置き換えます。本体のインストールは要りません。用意していない名前を読む部品は動きません。
- React のクラスの部品に対応します。`componentDidCatch` などのエラーの境界と、`shouldComponentUpdate` は呼びません。
- `.js` の中の JSX、`__DEV__`、ES モジュールの中の `require()` (画像やフォントを含む) に対応します。
- `package.json` の `react-native` の指定と `exports` の `react-native` 条件を使います。
- `react-native` に依存するパッケージでは、`.native.js` のファイルがあれば優先し、共通の版がなければ `.ios.js`、`.android.js` の順に選びます。変換結果はすべての OS で共通なので、OS ごとに別のファイルにはなりません。
- Flow の型注釈を含むソースと、`react-native/` で始まる内部のファイルは読めません。
- 前に作ったアプリで型検査を通すには、`tsconfig.json` の `paths` に `react-native` などの行を足します。`examples/counter/tsconfig.json` と同じ書き方です。

## Node.js とブラウザ向けのパッケージ

- `package.json` の `browser` (入口、ファイルの置き換え、`false`) と `exports` の `browser` 条件を使い、Node.js の機能を使わない版を選びます。
- 次の Node.js のモジュールは、よく使う範囲を Ruvo が用意します。`node:` を付けた名前でも読めます。npm パッケージでは、同じ名前のパッケージ (`buffer` など) が入っていれば、そちらを使います。

| モジュール | 使える範囲 |
|---|---|
| `buffer`、`string_decoder` | `Buffer` と文字コードの変換 |
| `stream`、`stream/promises`、`stream/web` | `Readable`、`Writable`、`Duplex`、`Transform`、`pipeline` |
| `crypto` | 要約 (MD5、SHA-1、SHA-2)、HMAC、PBKDF2、乱数、`randomUUID`、`timingSafeEqual` |
| `events`、`util`、`assert`、`path`、`url`、`querystring` | よく使う関数とクラス。`path` は `/` 区切りだけ |
| `http`、`https` | 送信だけ。`http://` の宛先には [`allowHttp`](network.md#http-で通信する) の設定が必要 |
| `process`、`os`、`timers`、`perf_hooks`、`async_hooks` など | 値を読む処理と、非同期の予約 |

- `Buffer`、`process`、`global`、`setImmediate` は、npm パッケージの中でそのまま使えます。
- アプリ自身のコードでも、上の表のモジュールを import できます。型が必要なら `@types/node` を入れます。
- `package.json` の `imports` (`#` で始まる名前)、`import.meta.url`、`try` の中の `require` に対応します。
- `fs`、`net`、`child_process`、`zlib` などは空のモジュールになります。読み込みは通りますが、その機能を使う処理は実行時に失敗します。

## ブラウザ標準の機能

iOS、Android、macOS、Windows、Linux でも、次の機能をブラウザと同じ名前で使えます。npm パッケージからも、アプリのコードからも使えます。追加の設定はありません。

- 通信: `fetch`、`Headers`、`Request`、`Response`、`FormData`、`Blob`、`File`、`XMLHttpRequest`、`WebSocket`
- 宛先と文字: `URL`、`URLSearchParams`、`TextEncoder`、`TextDecoder`、`atob`、`btoa`
- 乱数と要約: `crypto.getRandomValues()`、`crypto.randomUUID()`、`crypto.subtle` の要約、HMAC、PBKDF2、HKDF
- 中止とイベント: `AbortController`、`AbortSignal`、`Event`、`EventTarget`、`DOMException`
- そのほか: `ReadableStream`、`WritableStream`、`TransformStream`、`structuredClone`、`MessageChannel`

```ts
const response = await fetch("https://example.com/items", {
	method: "POST",
	headers: { "content-type": "application/json" },
	body: JSON.stringify({ name: "sample" }),
});
const items = await response.json();
```

axios、ky、GraphQL のクライアント、Supabase、`uuid`、`nanoid`、`jose`、`jsonwebtoken` (HMAC の署名) などが、この仕組みで動きます。使うファイルがある機能だけをアプリに入れるので、使わないアプリの大きさは変わりません。ブラウザでは、ブラウザ自身の機能を使います。

## 制限

- `window` と `document` はありません。DOM を操作するライブラリは動きません。
- Node.js のネイティブアドオン (`.node`)、ファイルの操作、別のプロセスの実行、サーバーとしての待ち受けを使うライブラリは動きません。
- 実行時に組み立てた名前の `require()` と `import()` は、呼んだ時点で失敗します。
- `fetch` と `XMLHttpRequest` で `http://` の宛先を使うには、設定の [`allowHttp`](network.md#http-で通信する) が必要です。送信と応答の本文は、それぞれ 8 MiB までです。`fetch` は応答を最後まで受け取ってから返し、逐次の受信はしません。Cookie は送らず、`Set-Cookie` は読めません。
- `WebSocket` は文字列だけを扱います。`ws://` の宛先には、同じ設定が必要です。バイナリとサブプロトコルは使えません。
- `crypto.subtle` の AES、RSA、楕円曲線の処理と、Node.js の `crypto` の暗号化、公開鍵の署名には対応しません。
- `Intl` は Android、Windows、Linux にはありません。`Intl` を使う日付や数値の書式は、そのライブラリの別の書式を使います。

## アプリに入れない部分

- `"sideEffects": false` のパッケージは、使う公開名の定義だけを取り込みます。`import * as ns from "x"` も、`ns.名前` の形でしか使わなければ同じです。
- `process.env.NODE_ENV` で分かれる開発用の分岐と、そこからだけ読むファイルは入れません。
- 配布版は、どこからも import されないモジュールを含めません。

`sideEffects` を書いていないパッケージと CommonJS は、ファイル単位で取り込みます。

## 危ない処理の確認

`ruvo check` と `ruvo build` は、アプリに入るパッケージに次の処理があると、パッケージ名とファイルを表示します。ビルドは止めません。

- 文字列からのコード実行 (`eval`、`Function`)
- 通信 (`fetch`、`WebSocket` など) と、コードに書かれた接続先
- プロセスの実行やファイル操作を前提にした読み込み
- Ruvo の端末機能や内部の値の利用
- インストール時に実行されるスクリプト (`postinstall` など)

これは静的な検査で、安全を保証するものではありません。難読化されたコードは見付けられません。インストール時のスクリプトは `npm install` の時点で実行済みです。

脆弱性の情報は、次のコマンドで調べます。

```sh
npm audit
```

インストール時のスクリプトを避ける場合は、次のように入れます。

```sh
npm install --ignore-scripts
```
