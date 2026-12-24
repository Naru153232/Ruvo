# 027 音声と動画の再生

状態: 音声を iOS、Android、macOS、Web に実装しました。動画は同じ土台の上に次の段階で作ります。ビルド、テスト、再生の確認は行っていません。

## 背景

仕様書 12 章の Video と、端末の音を鳴らす機能は、どちらも OS の再生機能を使います。一回で終わる端末操作と違い、一つの再生から準備、再生、位置、終了の通知が何度も届きます。

## 判断

- SDK は再生ごとに番号を付け、`["media", 番号, "open", 種類, 場所]` と `play`、`pause`、`seek`、`volume`、`loop`、`muted`、`close` を Engine に渡します。Engine は番号をそのままホストに使います。番号は同じ JS の中で再利用しないので、閉じた後に届いた通知を捨てられます。
- ホストの通知は `ready`、`playing`、`paused`、`time`、`ended`、`blocked`、`failed` の 7 種類で、Engine が `mediaEvent` として SDK に渡します。数字だけを受け渡す Web と Android は、`velix-platform` の `MediaCommand::encode` と `MediaEvent::decode` の番号を共用します。
- 再生できる場所は、同梱したファイル（`velix-asset:`）と https の URL だけです。同時に開けるのは 32 件までです。
- 背面で鳴らし続けるには OS への宣言が要ります。iOS と Android は宣言せず、背面に移ると Engine が止め、前面に戻ると再開します。macOS とブラウザは鳴らし続けます。
- ほかのアプリが鳴らし始めたときや、ブラウザが利用者の操作前の再生を断ったときは、`paused` か `blocked` で知らせ、勝手に再開しません。
- 使うアプリだけに処理と許可が入るよう、`velix/audio` を読み込むアプリでだけ Cargo の `audio` 機能、Android の `MediaPlayback.java`、Web の `media.js` を組み込みます。Android の同梱版は、音声を使うときだけ通信の権限を宣言します。開発用のホストは常に含みます。
- 動画は `video` 機能を `media` の上に足し、表示の位置をホストに渡す重ね合わせの仕組みを WebView と共用します。

## 各ホスト

| ホスト | 再生 | 備考 |
|---|---|---|
| iOS、macOS | AVPlayer（`velix-media-apple`） | 同梱ファイルは一時ファイルに書いて開き、閉じると消す。iOS は再生の開始時に音声セッションを再生用にする |
| Android | MediaPlayer（`media/MediaPlayback.java`） | 同梱ファイルはメモリから読む。音声フォーカスを取り、失ったら止める |
| Web | audio 要素（`web/media.js`） | 同梱ファイルは Blob の URL にする |

## 制約

- 状態と位置は約 0.25 秒ごとに届きます。再生の開始と停止は SDK が先に状態を変え、ホストの通知で確定します。
- Linux、Windows、headless は対応していないことを返します。
- 見直す条件: 背面での再生、ロック画面の操作、配信形式（HLS など）の明示的な対応が必要になったとき。
