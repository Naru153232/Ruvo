# Ruvo 0.1.0 の構成

開発者が編集するファイルは TypeScript、TSX、CSS です。コンパイルと SDK が JS の処理を担い、Rust が UI と描画を管理します。アプリを動かすプロセスは対象ごとに独立しています。

```text
src/App.tsx ──┬─ TypeScript の型検査
              └─ OXC で TSX を変換 ─────┐
src/App.css ──── 構文検査と依存の解決 ──┼─ 変換結果
画像・フォント ── 内容の読み込み ─────────┘
                              ├─ dev   → ローカルの開発接続
                              └─ build → 同梱 JS とリソース

OS 入力 → Platform の Event → Rust Engine → SDK のイベントハンドラー
                                  ↑               ↓
                           UI ツリーの更新 ← 差分操作の配列
                                  ↓
                  CSS → レイアウト → Scene → ホストの描画先
```

## 実行時の責務

| 実装 | 所有するもの | 境界 |
|---|---|---|
| [Compiler](../crates/ruvo-compiler/src/lib.rs) | 依存グラフ、変換・素材のキャッシュ、最後に成功したスナップショット | 型検査は CLI から公式 TypeScript を呼ぶ |
| [SDK](../packages/ruvo/src/index.ts) | 状態、購読、コンポーネントのインスタンス、ハンドラー | `commit` で変更操作をまとめ、`onEvent` で通知を受ける |
| [Engine](../crates/ruvo-engine/src/engine.rs) | UI ツリー、スタイル、配置、入力状態、アニメーションと描画命令 | OS 固有 API を直接呼ばない |
| [Platform](../crates/ruvo-platform/src/lib.rs) | ホスト、文字、JS、描画の契約 | 画面の大きさ、座標、時間、イベントと命令の表現を共有する |
| [Apple の共通ホスト](../crates/ruvo-host-apple/src/lib.rs) | JavaScriptCore の起動、同梱ファイル、保存先、撮影とダイアログの依頼 | UIKit と AppKit の操作は各 OS が担当する |
| [Protocol](../crates/ruvo-protocol/src/lib.rs) | 開発用メッセージと同梱リソースの型 | 文字列のメッセージとバージョンを定義する |
| [CLI](../crates/ruvo-cli/src/main.rs) | 検査、監視、起動、接続、ホストの準備、ローカル成果物の作成 | アプリの状態は各ホストに置く |

## 1 回の操作

1. ホストが座標やキーボード操作を論理単位のイベントに変換します。
2. Engine がクリップ、重なりや変形を踏まえて対象を決め、JS へノード ID とイベントを通知します。
3. SDK がハンドラーを実行し、更新をまとめます。前回の要素と今回の要素を型とキーで対応付け、要素の生成、変更、並べ替えと破棄を Rust に伝えます。
4. Rust がスタイルとレイアウトを計算し、必要なフレームを要求します。ホストが `Scene` を描画し、アクセシビリティ用の要素も更新します。

## 所有権と終了

Engine と JS 実行環境はホストの画面処理スレッドに置きます。別スレッドで受け取った更新はホストの処理ループへ渡します。JS の関数を Rust のノードに保存せず、ID を介してイベントを渡します。配列や画像は所有者が変わる場所でコピーまたは寿命を明示し、画面破棄時にホストの参照も解放します。入力変換中に同一値を書き戻す場合は、変換状態を保持します。

Rust の所有権だけでは JS の購読や OS オブジェクトの解放を保証できません。購読は解除関数で止め、外部リソースを作るコンポーネントには破棄時の後処理を指定します。反復更新時のメモリは [ベンチマーク](benchmarks.md) で追跡します。

[Apple の描画処理](../crates/ruvo-render-apple/src/lib.rs) は、[CPU 描画](../crates/ruvo-render-cpu/src/lib.rs) に表示用の領域を一時的に貸し出します。描画後はレイヤーが画像を保持する間、画素を書き換えません。Core Graphics から解放の通知が届いた領域だけを、次の描画で使い回します。選択の根拠は [メモリ管理の記録](decisions/memory.md) にあります。

## 開発時と配布時

開発用の受信処理は `development.js`、`scope.js` と `ruvo-dev-client` に分離しています。配布時は固定されたモジュール関数の表を `package.js` で読み込み、スタイルとアセットを別に読み込みます。Web は静的ファイル、Apple はアプリ内のリソース、Android は APK 内の assets を使います。

[設計判断](decisions/README.md) ・ [コンパイラ](compiler.md) ・ [共通エンジン](rust-engine.md) ・ [ホスト](platform-abstraction.md) ・ [検証範囲](platform-support.md)
