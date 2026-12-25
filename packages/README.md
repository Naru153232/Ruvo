# packages

npm に公開する単位を 1 フォルダーずつ置きます。Rust の本体は [`crates/`](../crates) にあります。

| フォルダー | npm の名前 | 役割 |
|---|---|---|
| `ruvo/` | `ruvo` | TypeScript の SDK と JSX ランタイム（`src/`）、`ruvo` コマンドの起動役（`bin/`） |
| `create-ruvo/` | `create-ruvo` | `bun create ruvo` / `npm create ruvo` の入口（`bin/`） |

アプリの雛形は `ruvo create`（`crates/ruvo-cli/src/project.rs`）の 1 か所だけで作ります。

## npm への公開

`ruvo init` / `ruvo create` で作るアプリは、`package.json` の依存に `ruvo` を持ち、部品と型は `node_modules/ruvo` にあります。CLI は公開前や `npm install` の前でも動くように、同じ中身を自分で置きます。版は CLI とそろえます。

公開は `packages/ruvo` で `npm publish` を実行します。同じ版は二度公開できません。

`create-ruvo` は、OS ごとのビルド済み CLI 本体を配る方法ができるまで公開しません（`"private": true`）。ホストのビルドに使う Ruvo のソース（`RUVO_SOURCE`）の配布も残っています。
