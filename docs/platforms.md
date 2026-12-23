# 対応プラットフォームと開発順

> 状態: 設計段階（未実装）。すべて予定です。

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

### 注意: Naru さんの優先順位との違い

Naru さんが別に示した優先順位は、次のとおりです。

1. 共通 Rust Engine、2. TypeScript / TSX Runtime、3. macOS での最小動作確認、4. iOS シミュレーター、5. Web、6. Android、7. Windows・Linux

仕様書では、iOS と Android は Phase 6 に、Web は Phase 4 の `velix dev web` に入っています。この 2 つの順番は食い違っています。どちらを採るかは、統合担当が決めます。決まるまで、このページは仕様書の順番を示します。

## 実装の進み具合

## 実装の進み具合

| プラットフォーム | 状態 |
|---|---|
| 共通 Rust Engine | 未マージ（作業中） |
| TypeScript / TSX Runtime | 未実装（予定） |
| macOS | 未実装（予定）。CLI の `macos` は一部実装（未マージ） |
| iOS シミュレーター | 未実装（予定） |
| Web | 未実装（予定） |
| Android | 未実装（予定）。着手は他ホストの共通境界が決まってから |
| Windows・Linux | 未実装（予定） |

実装が進んだら、この表を更新します。

## 関連ページ

- [全体構成](overview.md)
- [CLI](cli.md)
