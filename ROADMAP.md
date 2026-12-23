# Velix 0.1.0 の進捗と完了条件

[初期仕様](docs/initial-specification.md) 第 40〜46 章に基づきます。今回の最初の到達点は macOS で操作できるカウンターです。続いて CSS、CLI、保存時の更新と仮想端末での起動を検証しました。番号は機能のまとまりを示します。後の段階の機能も一部先行しています。

## 段階ごとの判定

| Phase | 判定 | 動作と確認方法 | 次に残る条件 |
|---|---|---|---|
| 0 設計 | 初期条件を確認 | [構成](ARCHITECTURE.md)、[所有権と技術選定](docs/decisions/README.md)、[開発規約](AGENTS.md)、[書式](CODING_STYLE.md)、環境の検査 | 他の OS でのツールと描画の差の記録 |
| 1 Hello Velix | macOS で確認 | [Hello](examples/hello/src/App.tsx) の TSX を変換し、Rust の命令から日本語、View、Text、背景を AppKit ウインドウに表示。拡大・復元と終了を確認 | フォントや画面倍率が異なるマシンでの比較 |
| 2 操作 | macOS で確認 | [カウンター](examples/counter/src/App.tsx) で加算、減算、リセット、当たり判定と再描画。自動テストで生成、破棄、購読解除を確認 | 長時間の実機試験、メモリ診断の拡充 |
| 3 CSS | 初期項目を確認 | [エンジン](crates/velix-engine) が色、文字、余白、gap、Flexbox、角丸、CSS 変数と className を扱う。構文エラーと優先順位を検査 | [未対応のプロパティと値](CSS_COMPATIBILITY.md) |
| 4 開発環境 | 初期項目を確認 | [CLI](docs/cli.md) と [コンパイラ](docs/compiler.md) で作成・起動・監視・差分変換。CSS と TSX の保存、状態維持、診断、修正後の復帰、ホスト再利用を確認 | 変更時に状態を保てる範囲の拡張、Cargo 中間生成物の容量管理 |
| 5 アニメーション | 基本機能を確認 | CSS の変形、透明度、トランジションとキーフレーム、[SDK の数値補間とばね](examples/motion/src/App.tsx)、動きの軽減、停止と再開を検査 | CSS の個別指定、端末ごとの滑らかさと消費電力 |
| 6 モバイル | 一部対応 | [iOS](crates/velix-shell-ios) と [Android](crates/velix-shell-android) で仮想端末の起動、同じ TSX と CSS の描画と更新。[両 OS の画面操作](docs/mobile-testing.md)、状態復元、2 本指の操作と入力 API を通した日本語変換を検証 | 実機の接続、署名・配布、タッチ操作と入力の実機試験 |
| 7 ネイティブ API | 一部対応 | [設定の保存、実行環境、配色、キーボードの高さ](docs/api/storage.md)、[文字列コピーと触覚](docs/api/device.md)、[テキストファイル](docs/api/files.md)、[ローカル通知と許可確認](docs/api/notifications.md)、[Android と iOS での撮影と Web の画像選択](docs/api/camera.md)、[Web、Android、iOS、macOS での位置の一回取得](docs/api/location.md)、[通信](docs/use/network.md)、[機密情報の保存](docs/use/secure-storage.md)、[生体認証](docs/use/biometrics.md)、[共有](docs/use/share.md)、入力とライフサイクル通知。4 環境で設定とファイルの復元を確認 | 実端末での触覚とコピーの検証、書類の選択、実機での撮影、位置と通知以外の権限や予約通知などを用途別に提供 |
| 8 複数環境 | 一部対応 | [WebAssembly と Canvas](crates/velix-shell-web)、4 環境同時開発、[画面なしの検査](crates/velix-shell-headless) | Windows と Linux のネイティブホスト、機種ごとの描画比較 |
| 9 描画 | 一部対応 | CPU 描画、文字の成形、画像、スクロール、支援技術への情報提供 | GPU、部分再描画の検証と有効化、高度な配置、読み上げの実機試験 |
| 10 最適化 | 一部対応 | 依存単位の再変換、[固定の JSX の集計と末端の再利用](docs/decisions/static-ui.md)、[同梱コードの遅延評価](docs/decisions/lazy.md)、ホストと Android DEX の再利用、[容量測定と古い世代の整理](docs/setup-and-cache.md)、開発用通信の分離、容量優先ビルド、保存、触覚、通知、撮影、数値補間の使用判定 | 配布ファイルの分割、静的な部分木全体の再利用、使用機能の抽出と未使用コード削減の拡張 |
| 11 開発支援 | 一部対応 | [導入](docs/getting-started/README.md)、[例](docs/examples/README.md)、[API](docs/api/README.md)、inspect と benchmark | エディター拡張、対話式の検査・計測、拡張機構、配布と API 安定化 |

## 画面遷移

[仕様書の第 25 章](docs/initial-specification.md) のうち、[Velix Router](docs/api/router.md) で履歴、タブ、モーダル、パス引数、リンク判定、Web の URL、キー操作、[iOS の端からの戻る操作](docs/decisions/back.md)、CSS の表示アニメーションと履歴の復元を実装しました。OS によるリンクからの起動、スワイプ中のプレビュー、ネイティブでの履歴の自動保存は残っています。

## 初期版の検収

- [実行手順、テスト、実機と仮想環境の区別](docs/verification.md)
- [各環境の対応範囲と配布形式](PLATFORM_SUPPORT.md)
- [実測した時間、メモリ、容量、再現手順](BENCHMARKS.md)
- [研究目標と残る計測](PERFORMANCE.md)

性能は複数の段階を統合した版を対象にしました。各段階だけを切り出した値はありません。最初の目標を満たしても、将来の全機能やすべての OS での性能を保証するものではありません。

## 次の開発順

1. 仮想端末の入力検査と実機を比較し、日本語キーボードの候補選択、選択メニュー、複数指の操作を確認する。
2. ネイティブ API ごとに必要な権限、拒否時の動作、対応環境とテストを定義する。
3. 描画性能と開発環境の容量を継続計測し、効果の大きい箇所から最適化する。
