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

## 開発の順番

1. 共通 Rust Engine
2. TypeScript / TSX Runtime
3. macOS での最小動作確認
4. iOS シミュレーターでの動作確認
5. Web での動作確認
6. Android での動作確認
7. Windows・Linux への対応

早い段階で複数のプラットフォームで動かし、アーキテクチャの問題を見つける方針です。

## 実装の進み具合

| プラットフォーム | 状態 |
|---|---|
| 共通 Rust Engine | 未実装（予定） |
| TypeScript / TSX Runtime | 未実装（予定） |
| macOS | 未実装（予定） |
| iOS シミュレーター | 未実装（予定） |
| Web | 未実装（予定） |
| Android | 未実装（予定） |
| Windows・Linux | 未実装（予定） |

実装が進んだら、この表を更新します。

## 関連ページ

- [全体構成](overview.md)
- [CLI](cli.md)
