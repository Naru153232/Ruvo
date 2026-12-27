# 011 撮影の依頼と一時プレビュー

## 背景と課題

[初期仕様の第 24 章](../initial-specification.md) は `ruvo/device` の `Camera.capture()` と、許可、失敗、中止、代役の設計を求めています。一枚を画面で確認するためにアプリが端末の写真全体へアクセスする必要はありません。原本には位置情報などが含まれる場合があり、寸法を検査せず展開するとメモリを使いすぎる可能性もあります。

## 検討した方法

カメラを直接制御すると撮影前の映像も扱えますが、権限と画面の寿命、割り込み、レンズ選択と機種ごとの対応が必要です。出力先の URI を指定して原本を読み込む方式では、利用終了後の保存先とアクセス権の回収が課題です。今回は利用者が撮影または選択した一枚を短時間表示する用途に絞りました。

## 採用した方法と理由

- [Android のホスト](../../crates/ruvo-shell-android/camera/CameraCapture.java) は `ACTION_IMAGE_CAPTURE` に出力先を渡さず、返答の `data` に入った `Bitmap` だけを受け取ります。撮影アプリの列挙は行わず、起動失敗も扱います。[Android の撮影 Intent](https://developer.android.com/reference/android/provider/MediaStore#ACTION_IMAGE_CAPTURE) と [パッケージの可視性](https://developer.android.com/training/package-visibility/use-cases) に従います。
- [iOS のホスト](../../crates/ruvo-shell-ios/src/ios/camera.rs) は `UIImagePickerController` を画面全体に開きます。カメラを使う前に [AVCaptureDevice の許可](https://developer.apple.com/documentation/avfoundation/avcapturedevice/authorizationstatus(for:)) を確かめ、未決定なら求めます。拒否された状態で開くと黒い画面になるためです。カメラか利用目的の文がなければ、許可の要らない写真選択に切り替えます。iPad の写真選択だけは、[UIKit の決まり](https://developer.apple.com/documentation/uikit/uiimagepickercontroller) に従って吹き出しで開きます。受け取るのは画像だけで、撮影日時や位置などの付加情報は読みません。[サムネイルの作成](https://developer.apple.com/documentation/uikit/uiimage/preparingthumbnail(of:)) で縮小し、元の大きさでの展開を避けます。
- [macOS のホスト](../../crates/ruvo-shell-macos/src/macos/camera.rs) には標準の撮影画面がないため、[AVCaptureSession](https://developer.apple.com/documentation/avfoundation/avcapturesession) の映像をウィンドウのシートに表示し、[AVCapturePhotoOutput](https://developer.apple.com/documentation/avfoundation/avcapturephotooutput) で一枚だけ撮ります。許可の確認は iOS と同じです。カメラの開始と停止は終わるまで戻らないため、専用の順番に動くキューで行います。写真は画像の中身だけを複製して展開し、長辺 640 画素に縮めて向きを直します。利用目的の文がない開発用ホストでは非対応として扱い、OS による終了を避けます。
- iOS の写真選択には `PHPickerViewController` もありますが、撮影と別の画面、返答、非同期の読み込みが必要です。今回は撮影と同じ処理で扱える既存の指定を選びました。この指定は OS で非推奨のため、廃止されたら置き換えます。
- [Web](../../packages/ruvo/src/device/camera-web.ts) は選択用の入力欄を使います。`capture` は端末への希望を表し、撮影を強制できません。中止を判定できるブラウザでだけ受け付けます。[capture 属性](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/capture) と [cancel イベント](https://developer.mozilla.org/en-US/docs/Web/API/HTMLInputElement/cancel_event) を参照しています。
- Web は [ヘッダー検査](../../packages/ruvo/src/device/camera-size.ts) 後に [createImageBitmap](https://developer.mozilla.org/en-US/docs/Web/API/Window/createImageBitmap) で読み、向きによる縦横の交換を許容します。Canvas から小さな PNG を書き出します。元のファイルの URL を作らず、変換後の一時 URL は交換時と解放時に取り消します。
- [Engine](../../crates/ruvo-engine/src/camera.rs) でネイティブの依頼番号と JS の応答番号を分けます。重複・中止済みの返答を捨て、乗算済み RGBA8 と寸法を検査して長辺 640 以下の画像を一枚保ちます。最大 1,638,400 バイトは一枚の画素配列の上限です。描画側のコピーや変換中の作業領域は別に必要です。
- [SDK](../../packages/ruvo/src/device/camera.ts) とネイティブの Engine は、押下を撮影と通知の確認・投稿で一回だけ使います。`cancel()` は結果の受け取りを止めます。未完了の OS 画面は勝手に閉じません。
- [機能選択](features.md) で Android の実装クラスと JNI の撮影処理を分け、カメラを使わない同梱版に撮影 Intent を残しません。iOS も Cargo の `camera` を選んだときだけ撮影処理を含めます。iOS は許可の確認、macOS は撮影にも `objc2-av-foundation` を使います。macOS も Cargo の `camera` を選んだときだけ含めます。

## 制約と見直す条件

Web アプリの JS は同じコンテキストの一時 URL を読めます。Ruvo は信頼するアプリの実行を前提にしています。出力先と利用者の同意を伴う原本保存、動画、配信、アプリごとの利用目的の文などを導入する際には、入力上限、利用目的の記述、保管と削除の設計を改めて検討します。

[API と制限](../api/camera.md) ・ [Android の検査](../../scripts/mobile/android/CameraChecks.java) ・ [SDK のテスト](../../packages/ruvo/test/camera.test.ts)
