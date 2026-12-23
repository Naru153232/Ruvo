# 依存関係

依存を足すときは、理由とコストをここに記録する。

## velix-compiler

| 依存 | 用途 | コスト |
|---|---|---|
| oxc / oxc_codegen 0.155 | TypeScript・TSX の解析、変換、ソースマップ。自作しないため。 | Rust 1.97 以上が必要。初回ビルドの大部分を占める。開発マシンでの compiler のみで、アプリには入らない。 |
| lightningcss 1.0.0-alpha | CSS の構文検査と行・列の報告。 | alpha 版。検査にしか使わないので差し替えられる。 |
| serde_json | JSON import の構文検査と行・列の報告。 | workspace で既に使っている。開発マシンのみ。 |
| tempfile(開発時のみ) | テスト用の一時プロジェクト。 | テストのみ。 |

## packages/velix

実行時の npm 依存はない。開発時のみ `typescript` と `@types/node` を型検査に使う。
