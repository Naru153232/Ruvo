# 028 音声と動画の再生

状態: 音声と Video 部品を iOS、Android、macOS、Windows、Linux、Web に実装しました。Linux は仮想の画面で再生を確認しました。Windows はコンパイルだけを確認し、ほかの OS の再生は確認していません。

## 背景

仕様書 12 章の Video と、端末の音を鳴らす機能は、どちらも OS の再生機能を使います。一回で終わる端末操作と違い、一つの再生から準備、再生、位置、終了の通知が何度も届きます。

## 判断

- SDK は再生ごとに番号を付け、`["media", 番号, "open", 種類, 場所]` と `play`、`pause`、`seek`、`volume`、`loop`、`muted`、`close` を Engine に渡します。Engine は番号をそのままホストに使います。番号は同じ JS の中で再利用しないので、閉じた後に届いた通知を捨てられます。
- ホストの通知は `ready`、`playing`、`paused`、`time`、`ended`、`blocked`、`failed` の 7 種類で、Engine が `mediaEvent` として SDK に渡します。数字だけを受け渡す Web と Android は、`ruvo-platform` の `MediaCommand::encode` と `MediaEvent::decode` の番号を共用します。
- 再生できる場所は、同梱したファイル（`ruvo-asset:`）と https の URL、`allowHttp` を設定したアプリの http の URL だけです。同時に開けるのは 32 件までです。
- 背面で鳴らし続けるには OS への宣言が要ります。iOS と Android は宣言せず、背面に移ると Engine が止め、前面に戻ると再開します。macOS、Windows、Linux、ブラウザは鳴らし続けます。
- ほかのアプリが鳴らし始めたときや、ブラウザが利用者の操作前の再生を断ったときは、`paused` か `blocked` で知らせ、勝手に再開しません。
- 使うアプリだけに処理と許可が入るよう、`ruvo/audio` を読み込むアプリでだけ Cargo の `audio` 機能、Android の `MediaPlayback.java`、Web の `media.js` を組み込みます。Android の同梱版は、音声を使うときだけ通信の権限を宣言します。開発用のホストは常に含みます。
- 動画は `video` 機能を `media` の上に足します。`ruvo/video` を読み込むアプリでだけ組み込みます。
- 映像は描画面に描かず、OS の表示を要素の位置に重ねます。Engine は描画のたびに `video` 要素の枠、見える範囲（スクロールと overflow の切り抜き）、見えるかどうかを `Overlay` の一覧にし、変わったときだけ `Platform::set_overlays` で渡します。後で WebView も `OverlayContent` に種類を足すだけで同じ仕組みを使えます。
- 重ねた表示の上には Ruvo の要素を描けません。後から描く固定の要素（Modal など）が重なると、その表示を隠します。変形、不透明度の途中の値、角丸の切り抜きは反映しません。
- 数字だけを受け渡す Web と Android は、`Overlay::encode` の 13 個の数（番号、再生の番号、合わせ方、操作部品、見えるか、枠、見える範囲）を使います。
- OS の再生操作（`controls`）は、今は Web だけが表示します。

## 各ホスト

| ホスト | 再生 | 備考 |
|---|---|---|
| iOS、macOS | AVPlayer（`ruvo-media-apple`） | 同梱ファイルは一時ファイルに書いて開き、閉じると消す。iOS は再生の開始時に音声セッションを再生用にする |
| Android | MediaPlayer（`media/MediaPlayback.java`） | 同梱ファイルはメモリから読む。音声フォーカスを取り、失ったら止める |
| Web | audio 要素と video 要素（`web/media.js`） | 同梱ファイルは Blob の URL にする |
| Windows | IMFMediaEngine（`win32/video.rs`） | 同梱ファイルはメモリから読む。`mfplat.dll` は実行時に読み込み、ない環境では対応していないことを返す |
| Linux | GStreamer の playbin（`linux/video.rs`） | 共有ライブラリーは実行時に読み込む。同梱ファイルは名前を消した一時ファイルから読む。変化は一定の間隔で読みに行く |

動画の重ね方は、iOS が描画ビューの上の切り抜き用 UIView と AVPlayerLayer、macOS が HostView の上の切り抜き用 NSView と AVPlayerLayer を持つ NSView、Android が RuvoView の上の FrameLayout と TextureView（`media/VideoOverlays.java`）、Web が canvas の上の div と video 要素、Windows が見える範囲の子ウィンドウと、その中の動画の大きさの子ウィンドウです。Linux は OS の表示を重ねず、GStreamer から受け取った画面を、描いた画素に写してから表示します。X11 では子ウィンドウに映せますが、Wayland で必要な別の面（subsurface）を winit が扱わないためです。画面はもともと CPU で描いて共有メモリで見せているので、どちらも同じ方法にそろえました。重ねた表示は入力を受けず、描画面に渡します（Web の `controls` を除く）。

## 制約

- 状態と位置は約 0.25 秒ごとに届きます。再生の開始と停止は SDK が先に状態を変え、ホストの通知で確定します。
- headless は対応していないことを返します。
- Windows の映像は、D3D の装置を渡さないので CPU で展開します。4K などで処理が重いときは、装置を渡す形に変えます。
- 見直す条件: 背面での再生、ロック画面の操作、配信形式（HLS など）の明示的な対応が必要になったとき。
