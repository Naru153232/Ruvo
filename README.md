# Velix

Velix は、共通の TypeScript / TSX / CSS で書いたソースコードから、モバイル（iOS、iPadOS、Android）、デスクトップ（macOS、Windows、Linux）、Web（Chrome、Safari、Firefox、Edge）向けのアプリケーションを開発するためのクロスプラットフォームフレームワークです。React、React Native、Flutter の役割を一つのエコシステムに統合することを目指しています。

最終的な目標は、開発者が TypeScript と CSS を習得するだけで、あらゆるプラットフォーム向けに高性能なアプリを作れることです。

正本の仕様書は [docs/initial-specification.md](docs/initial-specification.md) です。このドキュメントは、その仕様書を機能ごとに分けて説明したものです。

> **現在の状態: 実装の作業中（main には未統合）**
> 各機能は PR で実装されています。main に入っているのは、Cargo ワークスペース、`velix-protocol`、仕様書、規約だけです。確認した範囲と未確認の範囲は [対応プラットフォームと開発順](docs/platforms.md) にまとめています。

## 開発コマンド（予定）

```sh
velix dev ios        # iOS シミュレーターを自動起動して接続
velix dev android    # Android エミュレーターを自動起動して接続
velix dev macos
velix dev windows
velix dev linux
velix dev web        # ブラウザを自動起動して接続
```

すべての環境でホットリロードに対応する予定です。

## ドキュメント

| ページ | 内容 |
|---|---|
| [全体構成](docs/overview.md) | 層の構成、対応プラットフォーム、設計の原則 |
| [Rust Engine](docs/rust-engine.md) | 共通エンジンの役割と crate の分け方 |
| [Platform Abstraction](docs/platform-abstraction.md) | OS ごとに分ける部分と、その trait |
| [Compiler](docs/compiler.md) | TypeScript / TSX / CSS の変換 |
| [Runtime と SDK](docs/runtime-sdk.md) | JS 実行環境と JS と Engine の境界 |
| [キャッシュと初回セットアップ](docs/setup-and-cache.md) | Engine の事前コンパイルとキャッシュ |
| [開発中の更新の流れ](docs/dev-update-flow.md) | 変更ファイルだけを送って画面を更新する流れ |
| [CLI](docs/cli.md) | `velix setup` と `velix dev` |
| [対応プラットフォームと開発順](docs/platforms.md) | 対応状況と実装の順番 |

## リポジトリの構成（予定）

| ディレクトリ | 内容 |
|---|---|
| `crates/velix-protocol` | CLI と Engine のメッセージ定義 |
| `crates/velix-engine` | 共通 Rust Engine |
| `crates/velix-platform` | プラットフォーム trait の定義 |
| `crates/velix-shell-*` | OS ごとの実装（macOS、iOS、Web など） |
| `crates/velix-js-jsc` | JavaScriptCore の接続（macOS と iOS で共用） |
| `crates/velix-compiler` | TypeScript / TSX / CSS の変換 |
| `crates/velix-cli` | `velix` コマンド |
| `packages/velix` | TypeScript SDK |
| `examples/hello` | 最初のサンプルアプリ |
| `docs/` | 機能別のドキュメント（このディレクトリ） |

## 関連する設計文書

担当間の取り決めは、設計文書 `velix-design-v1.md` にまとめています。ドキュメントはこの設計を基にしています。
