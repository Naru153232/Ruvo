# packages

npm に公開する単位を 1 フォルダーずつ置きます。Rust の本体は [`crates/`](../crates) にあります。

| フォルダー | npm の名前 | 役割 |
|---|---|---|
| `ruvo/` | `ruvo` | TypeScript の SDK と JSX ランタイム（`src/`）、`ruvo` コマンドの起動役（`bin/`） |
| `create-ruvo/` | `create-ruvo` | `bun create ruvo` / `npm create ruvo` の入口（`bin/`） |

アプリの雛形は `ruvo init`（`crates/ruvo-cli/src/project.rs`）の 1 か所だけで作ります。

## npm への公開

`node scripts/publish-npm.ts` で公開します（`--dry-run` で中身の確認だけ）。版は `ruvo/package.json` のもので、CLI とそろえます。

| npm の名前 | 中身 |
|---|---|
| `@ruvodev/core` | `ruvo/src`。アプリには `ruvo` の別名で入れる |
| `@ruvodev/cli` | `ruvo` コマンドの起動役 |
| `@ruvodev/source` | ホストのビルドに使う Rust と SDK のソース（git 管理のファイルだけ、テストは除く）。MIT |
| `@ruvodev/cli-<OS>-<CPU>` | ビルド済みの本体。macOS、Linux、Windows の x64 と arm64 を Mac で作る |

`ruvo init` で作るアプリは、CLI と同じ版の `"ruvo": "npm:@ruvodev/core@版"` に依存します。SDK は CLI より先に公開します（`publish-npm.ts` の順）。`init` は最後にインストールまで行います。

`create-ruvo` はまだ公開しません（`"private": true`）。
