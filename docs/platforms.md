# 対応プラットフォームと開発順

> 状態: 各ホストは PR で実装済み（main には未統合）。確認した範囲は下の表を参照してください。

## 対応プラットフォーム

### Mobile

- iOS
- iPadOS
- Android

### Desktop

- macOS
- Windows
- Linux

### Web

- Chrome
- Safari
- Firefox
- Edge

### 将来的な拡張

- watchOS
- Wear OS
- tvOS
- Android TV
- visionOS
- 車載ディスプレイ
- 組み込みデバイス

## 開発の順番（正本: 仕様書 40 章のロードマップ）

仕様書では、次の Phase の順に進めます。

1. **Phase 0 — Architecture**: 技術選定、実行方式、Rust と TypeScript の接続、描画方式、メモリモデル、規約、最小構成の決定
2. **Phase 1 — Hello Velix**: Rust Core、TypeScript 実行、TSX 変換、JSX ランタイム、macOS のネイティブウィンドウ、View、Text、基本レイアウト、背景色
3. **Phase 2 — Interactive UI**: Button、クリックイベント、state、UI 更新、ヒットテスト、ノード破棄、リソース解放、カウンターアプリ
4. **Phase 3 — CSS**: CSS 読み込みと解析、className、Flexbox の基本、border-radius、CSS 変数
5. **Phase 4 — Developer Experience**: Velix CLI、プロジェクト生成、`velix dev macos`、`velix dev web`、ファイル監視、CSS と TSX のホットリロード、状態保持、エラー表示、増分ビルド、ビルドキャッシュ
6. **Phase 5 — Animation**: transition、transform、opacity、@keyframes、animation、easing、Spring、モーション軽減
7. **Phase 6 — Mobile**: iOS ホスト（`velix dev ios`、シミュレーター自動起動）、Android ホスト（`velix dev android`、エミュレーター自動起動）、実機接続、タッチイベント、モバイル向けホットリロード
8. **Phase 7 — Native APIs**: Clipboard、FileSystem、Storage、Platform、Haptics、Camera、Permissions、Notifications
9. **Phase 8 — Cross Platform**: Windows、Linux、WebAssembly の最適化、複数デバイス同時開発、共通描画の精度向上
10. **Phase 9 — Advanced Rendering**: GPU レンダリング、高度なレイアウト、差分描画、テキストと画像の処理、アクセシビリティ
11. **Phase 10 — Compiler Optimization**: 独自 IR、静的 UI の最適化、未使用コードの削除、バイナリサイズと開発環境の軽量化
12. **Phase 11 — Ecosystem**: 公式ドキュメント、サンプル、VS Code 拡張、DevTools、プラグインシステム、安定した公開 API

最初の開発（MVP）は Phase 0 から Phase 2 までを完成させ、その後 CSS とホットリロードの最小機能を優先します（仕様書 41 章）。

### 検証の順序

各機能の完了条件は仕様書 40〜43 章で管理します。移植に必要な境界を早く検証するため、
共通エンジンと TSX 実行環境を macOS で確認し、続いて iOS シミュレーター、Web、
Android、Windows・Linux で確認します。開発中のホストも共通のテストに参加できます。

## 実装の進み具合

| プラットフォーム | 状態 |
|---|---|
| 機能 | 状態（PR、main 未統合） | 確認した範囲 | 未確認 |
|---|---|---|---|
| 共通 Rust Engine（PR #6） | 実装あり | Linux でテスト 77 件、`velix dev headless` でカウンター | Mac、iOS、Android での表示と操作 |
| TypeScript / TSX Runtime（Compiler・SDK、PR #3、#4） | 実装あり。`computed`、`effect`、`batch` は Codex が手元で実装済み（main には未統合） | モックホストでのテスト、本物のエンジンとの結合 | 実エンジンとの結合 |
| CLI（PR #1） | `setup`、`dev` は実装あり。`create`、`doctor`、`check` は統合担当が実装中 | Linux で代役のシェルを使い setup → dev → 差分送信 | Mac での起動、ブラウザの自動起動 |
| Web（PR #5） | 実装あり | Chromium で、操作、日本語入力、保存での更新、エラーからの復旧 | Safari、Firefox、Edge、実機のブラウザ |
| macOS（PR #8） | 実装あり | Linux の JavaScriptCore でテスト、`velix-js-jsc` の単体テスト | Mac での起動と表示。リンクも未確認 |
| iOS シミュレーター（PR #7） | 実装あり | aarch64 ios-sim の clippy、Linux でのシミュレーション描画 | シミュレーターと実機での起動と表示 |
| Android（PR #9） | 実装あり | Java のコンパイル、JVM での JNI テスト | SDK、NDK、APK の作成、端末での起動 |
| Windows・Linux | 未実装（予定、Phase 8） | — | — |

実機での検証の順番は、macOS、iOS シミュレーター、Web、Android です。

実装が進んだら、この表を更新します。

## 関連ページ

- [全体構成](overview.md)
- [CLI](cli.md)
