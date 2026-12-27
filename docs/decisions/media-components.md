# 020 Canvas、Video、WebView の型とホストの処理

状態: Canvas は実装済み。Video は [028 音声と動画の再生](media.md) で実装しました（未検証）。WebView は [036](native-pages.md) で実装しました（未検証）。属性の名前は下の案から変えています。

仕様書 12 章の 3 部品は、文字や矩形の描画だけでは作れず、各ホストの処理が必要です。

## SDK の型の案

| 要素 | 属性 |
|---|---|
| `Canvas`(実装済み) | `commands`(矩形、円、線、多角形、曲線、文字、画像の命令の配列)、`onPointer*` |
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

- 四角形と円は、今ある描画命令(塗り、輪)に変えます。曲線、多角形、線、破線は、共通のパスの命令 `Command::Path` と `Command::Stroke` で描きます。SVG の表示も同じ命令を使えます。
- 円形のグラデーションは `Brush::Radial` です。横と縦の半径を持つので、CSS の楕円の `radial-gradient()` にも使えます。
- 円弧は Engine が曲線に変え、描画先には直線と曲線だけを渡します。
- macOS、iOS、Android、Linux、ヘッドレスは共通の CPU の描画を使います。Web は Canvas 2D の同じ機能に渡します。端の画素は、描画先のアンチエイリアスの違いで少し変わります。
- グラデーションの途中の色は、CSS と同じく透明度を掛けてから混ぜます。Canvas 2D は掛けずに混ぜるため、Web では透明度の違う色の間を 16 に分けて近づけます。線形グラデーションの CSS の背景にも効きます。
- Canvas 2D では、線に変形したグラデーションを使うと太さも変わります。円形のグラデーションの線は、別の描画対象に引いてから色を付けます。
- 画像は、SDK が見えない `image` を中に置いて読み込みます。解放と差し替えは `image` と同じ処理を使います。
- 図形の文字には OS の文字サイズの倍率を掛けません。座標で合わせた図形とずれるためです。
- 描けない命令は飛ばし、残りを描きます。座標と長さは絶対値 1,000,000 まで、命令は 20,000 件までです。

[命令の検証](../../crates/ruvo-engine/src/canvas.rs) ・ [パスの読み取り](../../crates/ruvo-engine/src/vector.rs) ・ [描画](../../crates/ruvo-engine/src/paint/canvas.rs) ・ [SDK](../../packages/ruvo/src/components/canvas.ts) ・ [使い方](../use/canvas.md)

## 進める順

Canvas、Video、WebView の順を推奨します。Canvas はホストの変更がほぼ要りません。
