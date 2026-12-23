# 全体構成

> 状態: 各機能は PR で実装済み（main には未統合）。確認した範囲は [対応プラットフォームと開発順](platforms.md) を参照してください。

## Velix とは

Velix は、TypeScript、TSX、CSS で書いたアプリを、複数の OS と Web で動かすためのフレームワークです。

- 1 つのソースコードから iOS、iPadOS、Android、macOS、Windows、Linux、Web 向けのアプリを作ります。
- 将来的には watchOS、Wear OS、tvOS、Android TV、visionOS、車載ディスプレイ、組み込みデバイスにも広げる予定です。
- 描画、レイアウト、状態管理などは共通の Rust Engine が担い、OS ごとの違いは Platform Abstraction の裏に隠します。

## 目指す姿

仕様書の標語は「Write once. Run everywhere. Stay lightweight.」です。仕様書の設計思想は、Simple、Fast、Safe、Lightweight、Consistent、Maintainable、Flexible、Accessible、Native、Universal の 10 項目です。

性能は、Rust を使ったことだけでは良いとは判断しません。メモリ、CPU、起動時間、ビルド時間などを実測して評価します。

正本の仕様書は [initial-specification.md](initial-specification.md) です。このドキュメントは、その仕様書を機能ごとに分けて説明したものです。

## 層の構成

```
TypeScript / TSX / CSS
        ↓
  Velix Compiler        ... 変換（ファイル単位）
        ↓
  Velix Runtime         ... JS の実行、SDK、JS と Engine の境界
        ↓
  Velix Rust Engine     ... UI ツリー、CSS、レイアウト、描画命令、イベント
        ↓
  Platform Abstraction  ... OS 固有の処理を trait で分離
        ↓
  iOS / Android / macOS / Windows / Linux / Web (WebAssembly)
```

各層の詳細は次のページにあります。

- [Rust Engine](rust-engine.md)
- [Platform Abstraction](platform-abstraction.md)
- [Compiler](compiler.md)
- [Runtime と SDK](runtime-sdk.md)

## 共通化する部分と、OS ごとに分ける部分

予定では、次を共通化します。

- UI ツリー
- レイアウト計算
- CSS エンジン
- 状態管理
- アニメーション
- 描画命令
- イベントシステム
- メモリ管理
- リソース管理
- TypeScript SDK
- コンパイラ

次は、プラットフォームごとの実装に分けます。

- ウィンドウ管理
- GPU バックエンド
- OS 標準 API
- タッチ、マウス、キーボード入力
- IME
- アプリケーションのライフサイクル
- 権限管理
- アクセシビリティ
- ビルドとパッケージング

## 設計の原則

最初の動作確認は macOS で行います。ただし、設計の初期段階から iOS、Android、Web への対応を前提にします。後からモバイル対応するためにコアエンジン全体を書き直す必要がある設計は避けます。

特に次の条件を初期から考慮します。

- モバイル端末のメモリ制約とバッテリー消費
- タッチイベント、マルチタッチ、ジェスチャー
- セーフエリア、画面回転、ソフトウェアキーボード
- バックグラウンド処理、アプリの一時停止と復帰
- OS ごとの JavaScript 実行の制約（iOS では JIT を使えない）
- WebAssembly との互換性

## 開発の分担

- **Claude 側**: 共通 Engine、Compiler、SDK、CLI、macOS / iOS / Web の各ホスト、Docs。
- **Codex 側**: 統合、main へのマージ、Mac での実機検証、AGENTS.md と書式設定、`examples/counter`、統合テスト、不足機能の補完。

各担当は自分の作業ブランチへ push し、main 宛ての PR を出すところまでを担当します。マージは統合担当が行います。

## 関連ページ

- [対応プラットフォームと開発順](platforms.md)
- [CLI](cli.md)
