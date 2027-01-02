# iOS と Android の画面を検査する

CLI で同梱版をビルドし、OS が公開した要素の名前や座標から画面を操作します。ホストの実装をテスト用に差し替えません。カウンター、文字入力、星を結ぶ、読書ノート、配色設定、和の色見本、お茶の時間、旅の一枚の 8 本を使います。Android では「いまの座標」も加えた 9 本です。

[開発環境](getting-started/README.md) を準備し、リポジトリ直下で次のコマンドを実行します。

```sh
npm ci --prefix packages/ruvo
cargo build --release --locked -p ruvo-cli
target/release/ruvo devices
```

## iOS

```sh
target/release/ruvo doctor ios
xcodegen version
node --experimental-strip-types scripts/verify-ios.ts
```

`node --experimental-strip-types scripts/verify-ios.ts "" glass` で[ガラスの検査](../scripts/mobile/glass/App.tsx)だけを実行できます。吹き出しの内外と通知の背面をタップし、[同梱版のテスト](../scripts/mobile/ios/GlassTests/GlassTests.swift)で UIKit の表示を調べます。iOS 26 以降は既定の `Popover` と `showToast` に `UIGlassEffect` が重なり、`glass: false` の指定時や閉じた後には残らないことを確認します。iOS 26 より前はどちらの表示でも OS のガラスを使いません。

`node --experimental-strip-types scripts/verify-ios.ts "" overlays` は[検査用の画面](../scripts/mobile/overlays/App.tsx)で、中央と左右のパネルの内側にあるボタン、背景タップ、背景で閉じない設定を確かめます。[同梱版のテスト](../scripts/mobile/ios/OverlayTests/OverlayTests.swift)では UIKit の画面の種類と位置、退場中の再表示と別の種類への切り替え、`Sheet` と `BottomSheet` の止まる高さの数、`native={false}` での表示も検査します。

`node --experimental-strip-types scripts/verify-ios.ts "" menus` は、[メニューの画面](../scripts/mobile/menus/App.tsx)を開きます。
通常のドロップダウンがボタンの下に出ることと、ツールバーの標準メニューで選択や中止ができることを調べます。
[同梱版のテスト](../scripts/mobile/ios/MenuTests/MenuTests.swift)では、標準メニューの項目の順や状態と、
`SystemButton` を押しても影を四角く切らず、親の枠からはみ出す部分だけを切る設定を確かめます。

`node --experimental-strip-types scripts/verify-ios.ts "" dates` は、日時選択とスクロールの回帰を[検証用の画面](../scripts/mobile/dates/App.tsx)で調べます。[同梱版のテスト](../scripts/mobile/ios/DateTests/DateTests.swift)は次の点を UIKit の部品で確かめます。

- 既定の `DateTimePicker` と、`display` を省いて `styles={{ trigger: { borderRadius: 16 }, band: { background: "#eee" } }}` を渡した `DateTimePicker` が `UIDatePicker` を使い、指定していない下限を付けない。
- OS のメニューを開いている間も、`MultiDatePicker` の `UICalendarView` が同じ部品のまま同じ位置に見える。
- 暦の月を続けて送る間、描画の間隔が長く空かない。
- `WheelPicker` を含む外側の一覧を送る間、`UIPickerView` が作り直されず、逆向きに動かない。

`testDateGestures` は暦を指で払って描画の間隔を測り、外側を指で引いた後の輪の値を調べます。指を動かしている間の輪の揺れは自動では検出できないため、実機かシミュレーターで目でも確かめます。描画の間隔のしきい値は仮の値で、この検査はまだ一度も実行していません。

iPad のトラックパッドの慣性は、[別のスクリプト](../scripts/verify-ios-trackpad.ts)が新しい iPad シミュレーターで調べます。まだ実行していません。入力欄の長押しのメニューは[こちら](../scripts/verify-ios-input-selection.ts)で調べます。これも未実行です。

`xcresulttool get test-results summary` を使える Xcode、iOS 17 以降の iPhone シミュレーター、XcodeGen が必要です。[実行スクリプト](../scripts/verify-ios.ts) は、利用できる機種と OS を選び、データを引き継がずに新しい検査専用端末を作ります。指定がなければ、番号の付いた iPhone を折りたたみの機種より先に選びます。参照する機種と OS を指定するときは、引数に既存の端末の UDID を一つ渡します。元の端末上で操作しません。XCTest の一件の実行時間は既定 180 秒、上限 240 秒です。検査が終了処理で止まっても `xcodebuild` 一回につき 15 分で中断を要求します。選択した件数と実行結果の成功数を照合し、検査終了時に作成した端末だけを削除します。

`secrets` は[検査専用のアプリ](../scripts/mobile/secrets/App.tsx)で、同梱版と開発版の安全な保存を架空の値で確かめます。`camera` は、利用目的の文を外した複製で写真選択の流れを、元のアプリでカメラの流れを調べます。iOS 26.5 と 27.2 のシミュレーターはシャッターを押しても写真を返さないため、カメラの流れはそこで失敗します。ほかの検査を止めないように最後に実行します。撮影の確認には実機が必要です。

[XCTest](../scripts/mobile/ios/Tests/RuvoTests.swift) のターゲットは [設定](../scripts/mobile/ios/project.yml) から一時生成します。テストは各アプリの識別子から同梱版を開き、実際のボタン名とテキストの存在を確かめます。文字入力の検査はソフトウェアキーボードを使います。参照先の UDID に続けて `input touch` などの名前を指定すると、そのサンプルだけを検査します。機種を指定しないでサンプルを絞るときは、UDID の代わりに空文字 `""` を渡します。

`input` では画面操作を終えてから、[日本語変換のテスト](../scripts/mobile/ios/InputTests/InputTests.swift) も実行します。検査用の Xcode ターゲットに対象サンプルの同梱版の実行ファイル、JS と素材をコピーし、キーボードの表示完了後にアプリが実装する `UITextInput` を呼びます。通常ビルドにテストのコードは入りません。

`navigation` では同じ仕組みで[支援技術のテスト](../scripts/mobile/ios/NavigationTests/NavigationTests.swift)を行います。`accessibilityActivate` で本とメモを開き、`accessibilityPerformEscape` で戻ります。非表示の要素や閉じた画面からの操作は失敗し、タブの先頭では何も閉じないことも確認します。VoiceOver の設定は変更しません。

新しい iOS シミュレーターでは端末が起動してから通知サービスが応答するまで時間差がありました。通知の検査前にランナー自身の設定を読み、応答を最長 100 秒待ちます。この操作は通知の許可を求めません。アプリの照会が時間切れになった場合は「未確認」の間、申請も投稿もできないことを確認します。一度の手動再確認でも「未設定」に戻れない場合は検査失敗です。

## Android

```sh
target/release/ruvo doctor android
adb devices
node --experimental-strip-types scripts/verify-android.ts emulator-5554
RUVO_TEST_ROTATE=1 node --experimental-strip-types scripts/verify-android.ts emulator-5554 counter
node --experimental-strip-types scripts/verify-android.ts emulator-5554 input touch
```

`emulator-5554` を起動済みの検査用 AVD のシリアル番号に置き換えます。`adb` が PATH にない場合は `ADB` に実行ファイルの場所を指定します。[実行スクリプト](../scripts/verify-android.ts) は仮想端末であることを確認し、検査ごとに異なるアプリ ID を使います。入力の直前に対象のウィンドウを照合します。実行中は端末をほかの作業に使わないでください。

末尾に `counter`、`input`、`touch`、`navigation`、`preferences`、`device`、`notifications`、`denied`、`camera`、`location` の名前を並べると対象を絞れます。横画面の検査を有効にするときは自動回転を有効にした AVD を使います。検査はエミュレーターを 90 度ずつ合計 4 回回し、元の向きに戻します。検査のためにインストールした APK は終了時にアンインストールします。

`input`、`touch`、`notifications`、`denied`、`camera` と `location` では [検査用 APK](../scripts/mobile/android.ts) を一時作成し、[Instrumentation](../scripts/mobile/android/RuvoChecks.java) を起動します。アプリと同じローカル開発用の鍵で署名し、操作ごとに前面と検査用 ID を照合します。タッチイベントと文字入力は対象アプリのビューだけに送り、検査用 APK も終了時に取り除きます。

## 位置の許可を拒否して検査する

`location` は専用の一時アプリで、起動だけでは測位せず、押下後の許可画面が対象の名前と位置権限を示す場合だけ拒否を選びます。拒否後の表示と OS の未許可状態を確認します。成功時の座標は [JNI](../crates/ruvo-shell-android/tests/jni.rs) と [JS エンジンの試験](../crates/ruvo-engine/tests/location.rs) で架空の値を使用します。

## 合成画像でプレビューを検査する

`camera` の通常起動では、Android は「写真を撮る」と最初の絵、iOS は OS の写真選択を開いて取り消し、続けて検査専用の端末に入れた 1280 × 640 の[合成画像](../scripts/mobile/picture.ts)を選びます。640 × 320 での表示と消去を確認します。Android はカメラ機能を備えた AVD を使います。

[撮影専用の検査](../scripts/mobile/android/CameraChecks.java) はアプリ内から開く画面を [ActivityMonitor](https://developer.android.com/reference/android/app/Instrumentation.ActivityMonitor) で受け止め、撮影用の Intent にもう一つ起動を止める処理を登録してからボタンを押します。OS のカメラ画面は開きません。外部への要求にデータ、URI や読み書きの許可が含まれないことを確認します。合成した二色の画像を返し、検査用アプリの描画面だけを `PixelCopy` で読み、左右の色と消去を調べます。画像をディスクに保存しません。

## 両環境での通知の検査

一時アプリを二つ作り、`notifications` は許可と即時投稿、`denied` は拒否と再確認を試します。OS の許可画面は検査専用のアプリ名と通知の文言が一致したときだけ操作します。日本語と英語の許可画面が対象です。Android 12 以前では実行時の通知権限がないため投稿だけを確認します。

## 確認する動作

| サンプル | 確認内容 |
|---|---|
| カウンター | 0 → 1 → 2、ホームからの復帰、1 への減算と 0 へのリセット。回転時も数値とタップ位置が一致 |
| 文字入力 | 表示名に `Sora72` を入力、挨拶の更新、消去ボタンが無効になること。iOS は編集中の領域とボタンが重ならないことも確認 |
| 日本語の編集 | `さ` → `さくら` → `桜`、絵文字の選択と削除、`桜の丘` への置換と表示。iOS は変換中の選択範囲、Android は再変換、入力接続の切り替え後に古い確定が届かないことも検査 |
| 星を結ぶ | iOS は 2 本指のタップ、リセットと 1 本指のタップ。Android は 1 本 → 2 本 → 番号順を入れ替えて移動 → 1 本 → 取り消しで 0 本となり、最大 2 点の記録をリセット |
| 読書ノート | 本棚 → 波の手紙 → メモ編集 → 詳細 → 本棚。Android は OS の「戻る」を使用。iOS は中央からの移動と左端の短い移動で画面が変わらず、長いスワイプで一画面ずつ戻ることも検査。続けて `Sea82` を保存し、再起動後に「メモ」タブから開く。Android は再起動後に元の本の画面へ戻ることも検査。削除の取り消し、削除、再起動後の空の一覧を確認 |
| 配色設定 | ダークを選び、保存後にアプリを再起動して設定を復元し、初期化 |
| 和の色見本 | 藍色から茜色への変更、`#AC3546`、読み仮名と選択中の状態を照合。コピー操作は行わない |
| お茶の時間 | 許可と拒否、設定の再確認、許可後の明示的な投稿。Android は登録された件数、識別子、題名と本文も検査 |
| 旅の一枚 | Android は 800 × 400 → 640 × 320 の縮小、撮り直しの中止、壊れた結果と大きすぎる画像の拒否、前の画像の維持、消去と再試行。iOS は写真選択の取り消し、1280 × 640 → 640 × 320 の縮小、消去 |
| いまの座標 | Android のみ。起動時に測位しないこと、許可画面での拒否、拒否後の表示と未許可状態 |

日本語の検査は OS の入力 API に候補と確定文字を送る方式です。キーボードの設定や辞書は変更しません。実際の日本語キーボードでの候補選択、実機での触感や音声読み上げは別に検証します。開発中の差し替えと復旧については [確認記録](verification.md) を参照してください。
