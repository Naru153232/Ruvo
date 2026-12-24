# packages

npm に公開する単位を 1 フォルダーずつ置きます。Rust の本体は [`crates/`](../crates) にあります。

| フォルダー | npm の名前 | 役割 |
|---|---|---|
| `velix/` | `velix` | TypeScript の SDK と JSX ランタイム（`src/`）、`velix` コマンドの起動役（`bin/`） |
| `create-velix/` | `create-velix` | `bun create velix` / `npm create velix` の入口（`bin/`） |

アプリの雛形は `velix create`（`crates/velix-cli/src/project.rs`）の 1 か所だけで作ります。

## 公開前に必要なこと

まだ公開していません。誤って公開しないように、どちらも `"private": true` にしています。

1. npm で `velix` と `create-velix` の名前が使えることを確認する。
2. ライセンスを決める。
3. OS ごとのビルド済み CLI 本体を配る方法を作る（今は `cargo install` が必要）。
4. ホストのビルドに使う Velix のソースを配る方法を作る（今は `VELIX_SOURCE` かリポジトリが必要）。
5. `"private": true` を外し、`velix`、`create-velix` の順に公開する。版はそろえる。
