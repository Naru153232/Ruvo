# Platform Abstraction

> 状態: 設計段階（未実装）。trait の名前と内容は設計中で、変わる可能性があります。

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
| macOS | 最初の動作確認に使う。加えて、画面なしで画像を出力する形も用意する予定 |
| iOS | iOS シミュレーターでの動作確認に使う |
| Web | WebAssembly と、ブラウザ自身の JS を使う |
| Android | 後の段階 |
| Windows、Linux | 最後の段階 |

## 通信は shell が持つ

ブラウザやモバイルのアプリは、外部からの接続を待ち受けられません。そのため、通信の向きを次のように決めます。

- CLI が WebSocket サーバーになります。
- Engine が WebSocket クライアントとして接続します。
- 接続先とトークンは、起動時に shell が受け取ります。デスクトップでは環境変数 `VELIX_DEV_URL` と `VELIX_TOKEN` を使う予定です。他の shell は、それぞれの方法で受け取ります。
- 通信の実体は shell が持ち、Engine はメッセージだけを扱います。

## 注意点

- OS ごとの制約（例: iOS で JIT が使えないこと）は、trait の裏に閉じ込めます。Engine 側の設計を OS ごとに変えないようにします。
- 描画は要求があったときだけ行います。描画面を失ったときに復元できる形にします。
