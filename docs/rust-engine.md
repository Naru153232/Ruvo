# Rust Engine

> 状態: 実装あり（PR #6、main には未統合）。Linux でテスト 77 件が通過し、`velix dev headless` でカウンターを表示。Mac、iOS、Android では未確認です。

## 実装されたクレート（PR #6）

| クレート | 役割 |
|---|---|
| `velix-platform` | ホストとの境界。描画命令、イベント、文字の配置、JS の型 |
| `velix-engine` | UI ツリー、CSS、Flexbox とブロックのレイアウト、入力と日本語変換、アニメーション、差分の更新 |
| `velix-js-quickjs` | QuickJS による JS の実行 |
| `velix-text-parley` | OS のフォントを使う文字の配置 |
| `velix-render-cpu` | GPU を使わない描画 |
| `velix-dev-client` | 開発サーバーとの接続 |
| `velix-shell-headless` | ウィンドウを使わずに動かし、画面を PNG に保存する |

制限: 入力欄は 1 行だけです。`display: grid` と `position: sticky` は未対応で、使うと警告が出ます。

## 役割

Rust Engine は、Velix の共通部分を担当します。プラットフォームに依存しない設計にし、次を扱います。

- UI ツリー
- レイアウト計算
- CSS エンジン
- 状態管理
- アニメーション
- 描画命令の生成
- イベントの処理
- メモリ管理
- リソース管理（画像など）

Engine は、OS、ウィンドウ、JavaScript エンジン、ソケット、スレッド生成、時計に直接依存しません。そのため、macOS だけでなく iOS、Android、Web でも同じ Engine を使えます。

## crate の分け方

| crate | 役割 |
|---|---|
| `velix-engine` | 共通部。UI ツリー、CSS、レイアウト、アニメーション、描画命令、イベント、リソース管理 |
| `velix-platform` | プラットフォームの trait を定義する。ウィンドウ、GPU、入力、IME、ライフサイクル、権限、アクセシビリティ、時計、通信、JS 実行 |
| `velix-shell-<名前>` | OS ごとの実装。最初は macOS と画面なし（画像出力）。その後 iOS、Web、Android |
| `velix-js-jsc` | JavaScriptCore の接続。macOS と iOS で共用する |
| `velix-protocol` | CLI と Engine の間で使うメッセージの定義 |

`velix-engine` は `wasm32-unknown-unknown` でもビルドできる状態を、最初から保つ予定です。

## 描画の段階

仕様書の構成では、描画は次の形で分けます。

```text
Render Tree → Display List → Renderer
Renderer: Metal / Vulkan / Direct3D / WebGPU / Software Renderer
```

- 最初の macOS では、Rust が作った描画命令を AppKit と Core Graphics の側で描きます（仕様書 41 章）。
- 将来は Metal などの GPU バックエンドに置き換えられるように、描画命令の境界を保ちます。

## 初期から守る条件

- **JS 実行は trait の裏に置く。** iOS は JIT を使えないため、インタープリターまたは JavaScriptCore を使う予定です。Web ではブラウザ自身の JS を使います。
- **描画は要求があったときだけ行う。** 常時ループにはしません。一時停止、再開、メモリ警告を受け取り、描画面を失っても復元できるようにします。
- **入力は共通のポインターイベントにする。** `pointerId` を持たせ、マウス、タッチ、マルチタッチを同じ形で扱います。ジェスチャーはその上に共通実装として作ります。
- **画面の情報は実行中に変わる値として扱う。** 画面の大きさ、倍率、向き、セーフエリア、ソフトウェアキーボードの領域が対象です。CSS では `env(safe-area-inset-*)` などで参照する予定です。
- **リソースには上限と解放手段を持たせる。** 画像などを扱うためです。モバイル端末のメモリ制約を考慮します。

## 優先して作る機能

次の機能を、早い段階で作る予定です。

- CSS 変数
- Flex レイアウト
- 角丸
- CSS と TSX の変更時の状態保持
- エラーからの復旧

## 他のページとの関係

- OS ごとの実装の分け方は [Platform Abstraction](platform-abstraction.md) を参照してください。
- Engine が受け取る更新の形は [Runtime と SDK](runtime-sdk.md) と [開発中の更新の流れ](dev-update-flow.md) を参照してください。
