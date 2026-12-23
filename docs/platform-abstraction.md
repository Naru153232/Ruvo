# Platform Abstraction

> 状態: 各ホストが実装済み（PR #5、#7、#8、#9。main には未統合）。trait の境界は `velix-platform` にあります。Web は Chromium で確認し、ほかのホストは実機やシミュレーターでの起動が未確認です。

## 役割

Platform Abstraction は、Rust Engine と各 OS の間に置く層です。Engine は OS の API を直接呼ばず、ここで定義する trait を通して必要な機能を受け取ります。

## trait の対象（予定）

`velix-platform` に、次の機能の trait を定義する予定です。

- ウィンドウと描画面
- GPU
- 入力（ポインター、タッチ、キーボード）
- IME
- アプリケーションのライフサイクル（一時停止、再開、メモリ警告）
- 権限
- アクセシビリティ
- 時計
- 通信
- JavaScript の実行

## OS ごとの実装

`velix-shell-<名前>` が、trait を OS ごとに実装します。

| shell | 位置づけ |
|---|---|
| macOS（`velix-shell-macos`） | 最初の動作確認に使う。AppKit で窓を作り、JavaScriptCore で JS を動かし、Rust の描画命令を描く。WebView は使わない。加えて、画面なしで画像を出力する形も用意する予定 |
| iOS（`velix-shell-ios`） | iOS シミュレーターでの動作確認に使う。WebView は使わない |
| Web（`velix-shell-web`） | WebAssembly と、ブラウザ自身の JS を使う |
| Android | 後の段階 |
| Windows、Linux | 最後の段階 |

### JavaScriptCore の接続

macOS と iOS は、JavaScriptCore の接続を共通のクレート `velix-js-jsc` に置きます。担当は Engine です。

### 担当

macOS、iOS、Web のホストは Engine 担当が実装します。`velix dev ios` と `velix dev web` の準備と起動は CLI 担当です。ホスト担当は、ビルド方法と接続先・トークンの渡し方を CLI 担当に伝えます。

## 通信は shell が持つ

ブラウザやモバイルのアプリは、外部からの接続を待ち受けられません。そのため、通信の向きを次のように決めます。

- CLI が WebSocket サーバーになります。
- Engine が WebSocket クライアントとして接続します。
- 接続先とトークンは、起動時に shell が受け取ります。デスクトップでは環境変数 `VELIX_DEV_URL` と `VELIX_TOKEN` を使う予定です。他の shell は、それぞれの方法で受け取ります。
- 通信の実体は shell が持ち、Engine はメッセージだけを扱います。

## 利用できるかどうかの判定

プラットフォーム固有の機能を使うときは、利用できるかを明示的に判定できる API を提供します（仕様書 7 章）。たとえば、カメラがない端末では、その機能の利用可否を呼び出し側で確かめられるようにします。

## 注意点

- OS ごとの制約（例: iOS で JIT が使えないこと）は、trait の裏に閉じ込めます。Engine 側の設計を OS ごとに変えないようにします。
- 描画は要求があったときだけ行います。描画面を失ったときに復元できる形にします。
