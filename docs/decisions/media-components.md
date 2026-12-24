# 020 Canvas、Video、WebView の型とホストの処理

状態: Canvas は実装済み。Video と WebView は提案で、実装していません。再生の土台は [025 音声と動画の再生](media.md) で音声から実装しました。

仕様書 12 章の 3 部品は、文字や矩形の描画だけでは作れず、各ホストの処理が必要です。

## SDK の型の案

| 要素 | 属性 |
|---|---|
| `Canvas`(実装済み) | `commands`(矩形、角丸、線、円、文字、画像の描画命令の配列)、`onPointer*` |
| `Video` | `src`、`autoPlay`、`loop`、`muted`、`controls`、`onPlay`、`onPause`、`onEnded`、`onError` |
| `WebView` | `src`(https の URL)、`allowedOrigins`、`onLoad`、`onError`、`onMessage` |

## 必要な処理

| 部品 | Engine | macOS / iOS | Android | Web |
|---|---|---|---|---|
| Canvas | 命令の検証、要素内の座標と切り抜き、描画命令への変換 | 追加なし(線の描画が増える場合は描画先) | 同左 | 同左 |
| Video | 場所と大きさ、切り抜き、重なりの通知、状態のイベント | AVPlayerLayer | SurfaceView と MediaPlayer | video 要素 |
| WebView | 同上 | WKWebView | android.webkit.WebView | iframe |

- Video と WebView は、描画面の上に OS の表示を重ねます。手前の要素(Modal など)との重なり順、スクロール中の追従、切り抜きの扱いを先に決める必要があります。
- Linux と Windows のホストは、対応するまで非対応のエラーを返します。
- WebView は、Web の内容を表示する部品に限ります。画面の構築には使いません(AGENTS.md)。
- WebView は、読み込み先の制限、JavaScript との通信の検証、ファイルへのアクセスの禁止を決めてから実装します。

## Canvas の決定

- 図形は、Engine が今ある描画命令(塗り、輪、四角形、画像、文字)に変えます。描画命令の種類を増やさないので、ホストの変更はなく、どの描画先でも同じ形になります。
- その代わり、曲線、多角形、図形のグラデーションはありません。必要になったら、パスの描画命令をすべての描画先に加えます。
- 画像は、SDK が見えない `image` を中に置いて読み込みます。解放と差し替えは `image` と同じ処理を使います。
- 図形の文字には OS の文字サイズの倍率を掛けません。座標で合わせた図形とずれるためです。
- 描けない命令は飛ばし、残りを描きます。座標と長さは絶対値 1,000,000 まで、命令は 20,000 件までです。

[命令の検証](../../crates/velix-engine/src/canvas.rs) ・ [描画](../../crates/velix-engine/src/paint/canvas.rs) ・ [SDK](../../packages/velix/src/canvas.ts) ・ [使い方](../use/canvas.md)

## 進める順

Canvas、Video、WebView の順を推奨します。Canvas はホストの変更がほぼ要りません。
