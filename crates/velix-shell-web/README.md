# velix-shell-web

共通 Engine を WebAssembly で動かす Web ホスト。画面は 1 枚の canvas に Canvas 2D で描き、
アプリの JS はブラウザ自身の JS で実行する。React などの UI フレームワークや DOM の部品は使わない。

## ビルドと配信

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --package velix-shell-web --target wasm32-unknown-unknown
```

`web/` の中身すべてと、できた `velix_shell_web.wasm` を `velix-shell-web.wasm` という名前で
同じ場所に置いて HTTP で配信する。wasm-bindgen などの追加ツールや JS のビルドは要らない。
wasm の Content-Type は `application/wasm` にする。

開発時は `velix dev web` を使う。接続先は起動中の CLI が同一オリジンの
`/__velix/dev.json` で提供する。ページは再読み込みのたびに設定を取得し、
接続用トークンを URL、ログ、ブラウザのストレージに残さない。

## 構成

| 場所 | 役割 |
|---|---|
| `src/text/` | `measureText` の結果を使った行の分割、キャレット、選択範囲 |
| `src/edit.rs` | ブラウザの入力欄の変化を Engine の編集操作に直す |
| `src/wasm/` | Engine の trait の実装と、JS との境界（wasm32 だけでビルド） |
| `web/` | イベントの監視、Canvas への描画、IME、開発サーバーへの接続 |

## 依存関係

| クレート | 理由 | コスト |
|---|---|---|
| `unicode-linebreak` | UAX #14 の改行位置。日本語の禁則を含み、ブラウザは JS から使える同等の機能を持たない | 実行時の依存なし。表を wasm に含む |
| `unicode-segmentation` | 合成文字や絵文字の途中でキャレットを止めないため | 実行時の依存なし。表を wasm に含む |

## テスト

```sh
cargo test --package velix-shell-web
node --test crates/velix-shell-web/tests/web/pure.test.mjs
```

## 制限

- 評価に eval を使うため、CSP で eval を禁じたページでは動かない。開発時専用。
- 右から左へ書く文字は描けるが、キャレットと選択範囲の位置が正しくならない。
- `register_font` に対応していない。フォントはブラウザと OS のものを使う。
- クリップボードの読み取りは入力欄への貼り付けだけに対応する。
- 支援技術に見せる要素をまだ作らないため、スクリーンリーダーでは読めない。
