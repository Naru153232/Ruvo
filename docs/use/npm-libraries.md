# npm ライブラリ

画面を持たない npm ライブラリ (日付、検証、状態、計算など) は、入れて import するだけで使えます。OS ごとのリンク作業や設定はありません。

```sh
npm install date-fns
```

```ts
import { format } from "date-fns";
```

ES モジュールと CommonJS の両方を読み込みます。

## Node.js とブラウザ向けのパッケージ

- `package.json` の `browser` (入口、ファイルの置き換え、`false`) と `exports` の `browser` 条件を使い、Node.js の機能を使わない版を選びます。
- npm パッケージが読む `events`、`path`、`util` は、よく使う範囲を Ruvo が用意します。`util` は `inherits`、`deprecate`、`promisify`、`format` です。
- `fs`、`net`、`crypto`、`stream`、`buffer` などは空のモジュールになります。読み込みは通りますが、その機能を使う処理は実行時に失敗します。同じ名前の npm パッケージ (`buffer` など) を入れると、そちらを使います。
- アプリ自身のコードからは、Node.js の組み込みモジュールを import できません。
- `window`、`document` はありません。DOM を操作するライブラリと、Node.js のネイティブアドオン (`.node`) は動きません。

## 読み込めても実行時に失敗するもの

iOS、Android、macOS、Windows、Linux の JavaScript エンジンには、ブラウザの `fetch`、`XMLHttpRequest`、`crypto`、`URL`、`TextEncoder` がありません。これらを呼ぶ処理 (axios の通信、`uuid` の `v4` など) は失敗します。通信は `ruvo/network` を使います。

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
