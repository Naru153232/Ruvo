# 015 位置情報の一回取得

## 背景と課題

[初期仕様の第 24 章](../initial-specification.md) にある `Location.current()` を提供します。利用者の許可と、端末が測位できるかは別々に扱います。個人の行動を推測できる値を、画面表示だけで暗黙に集めることを避けます。

## 検討した方法

Web の `getCurrentPosition` は一件だけ必要な場合に簡単に使えますが、開始後に取り消す手段がありません。継続的に測位する API は、停止し忘れた場合に位置を繰り返し受け取ります。今回は、SDK の[ブラウザ用実装](../../packages/ruvo/src/device/location-web.ts) の内部で `watchPosition` を開始し、最初の応答か中止で必ず `clearWatch` を呼びます。[W3C Geolocation の位置取得と停止](https://www.w3.org/TR/geolocation/#clearwatch-method)

## 決定

- 位置を求める[操作](../../packages/ruvo/src/device/location.ts)は、通知や撮影と共通の押下の記録を消費します。許可状態の照会だけでは位置を取得しません。Web の監視は背面に移ったときも停止します。
- Web では高精度を要求せず、過去の値の再利用を要求しません。測位に 15 秒、許可待ちを含む SDK の待機に 30 秒の上限を設けます。タイマーは実行環境の停止や負荷で遅れる場合があります。[Geolocation のオプション](https://www.w3.org/TR/geolocation/#position_options_interface)
- [境界での検査](../../packages/ruvo/src/device/location-data.ts) は緯度、経度、水平精度、取得時刻を検証した上で 0.01 度単位に丸めます。緯度・経度のずれをそれぞれ最大 0.005 度と見込み、水平精度に 800 m を加えて目安として表示します。高度、方位、速度、識別子、測位元のエラー文は渡しません。SDK は履歴を保存しません。
- [テスト用の代役](../../packages/ruvo/src/device/location-mock.ts) は OS に触れず、実際と同じ検査と丸めを使います。位置情報の型や代役だけを使うアプリにブラウザの測位処理は入りません。SDK に実行時 npm 依存は追加していません。Rust では、Apple 用のクレートだけが `objc2-core-location` を使います。

## Android の実装

- [CLI](../../crates/ruvo-cli/src/config.rs) は SDK の使用判定だけで位置の権限を決めます。以前は `permissions.location` の指定も求めていましたが、利用者が追加の設定をしなくて済むように外しました（2026-12-24）。`ruvo/device` を名前空間で読み込むと全機能が含まれ、位置の権限も入ります。Android の同梱版には位置を使うときだけ `ACCESS_COARSE_LOCATION` と測位クラスを加えます。正確な位置や背面用の権限は要求しません。[Android の位置権限](https://developer.android.com/develop/sensors-and-location/location/permissions)
- [Rust の受付処理](../../crates/ruvo-engine/src/location.rs) は形式、押下と依頼番号を検査します。端末側の番号を分離し、背面に移ったら SDK を経由しない入力も含めて中止します。[境界](../../crates/ruvo-platform/src/location.rs) で値を検証し、丸めた座標だけを JS に渡します。
- [Android の測位](../../crates/ruvo-shell-android/location/ApproximateLocation.java) は許可後に操作可能な画面へ復帰してから測位を始めます。API 30 以降の `getCurrentLocation` と `CancellationSignal` を使用します。API 31 以降では有効な統合測位元を優先し、それ以外では有効なネットワーク測位元を使います。[Android LocationManager](https://developer.android.com/reference/android/location/LocationManager)
- [同梱ファイルの検査](../../scripts/verify-android-location.ts) で利用の有無と明示設定を独立して確認します。共有の開発用ホストは位置の許可を持ちません。

## Android の開発版での扱い

2026-12-24 に変更しました。利用者が追加の設定なしで開発中も位置を使えるように、共用の開発用 APK と iOS シミュレーターの開発用アプリに位置の権限を加えます。別のプロジェクトに許可を引き継がないように、CLI が起動のたびに許可を取り消します。macOS の開発版は取り消す手段がないため非対応のままです。以下は変更前の判断の記録です。

`ruvo dev android` の開発用アプリは、どのプロジェクトでも同じ ID `dev.ruvo.shell` を使います。Android の許可はアプリの ID ごとに記録されるため、ここに位置の権限を加えると、あるアプリのために許可した位置を、次に起動した別のプロジェクトも確認なしで読めます。位置を使わないアプリも権限を持つことになり、[初期仕様の第 37 章](../initial-specification.md) の「不要なネイティブ権限を要求しない」に反します。

次の三つを比べ、一つ目を選びました。

1. 開発版は非対応のままにし、[代役](../../packages/ruvo/src/device/location-mock.ts) で画面と失敗時の処理を試す。許可画面は同梱版をエミュレーターに入れて確かめる。
2. 共用の開発版に権限を加える。手軽だが、上の問題がある。
3. 位置を使うアプリだけ、専用の ID を持つ開発版を作る。権限は混ざらないが、アプリごとに APK の作成と導入が増え、保存領域の分け方と接続設定の渡し方も変わる。

開発版では `Location.isAvailable()` が `false`、許可の照会と取得は `unavailable` になります。値を偽って成功させることはありません。通知は開発版でも試せますが、許可は共用アプリ全体に対するものです。測位の実装を保存のたびに確かめる必要が出たら、三つ目を検討します。

## macOS と iOS の実装

[共通の窓口](../../crates/ruvo-location-apple/src/platform.rs)で許可状態の確認と、Engine の処理中に届いた依頼の保留・中止を扱います。保留中に中止した場合は OS の測位を始めません。窓口は各ホストで位置情報を有効にしたときだけ組み込みます。

- [Apple 用のクレート](../../crates/ruvo-location-apple/src/service.rs) は Core Location の `requestLocation` を使い、応答を一件だけ受け取ります。精度には `kCLLocationAccuracyReduced` を指定します。[CLLocationManager](https://developer.apple.com/documentation/corelocation/cllocationmanager)
- 許可待ちから測位までの[順序](../../crates/ruvo-location-apple/src/flow.rs) は OS の呼び出しから切り離し、どの環境でも試験します。許可待ちの間に中止した依頼は、後から許可されても測位を始めません。
- 許可画面が出ると、アプリは前面にあっても非アクティブになります。それだけでは中止せず、背面に移ったときと、SDK からの中止で破棄します。
- Android と同じ条件がそろうときだけ、[CLI](../../crates/ruvo-cli/src/platform/apple.rs) が Info.plist に目的の説明を加えます。説明のないアプリは非対応とみなすため、共用の開発用ホストからは許可を求めません。
- iOS では `NSLocationWhenInUseUsageDescription` を使い、`NSLocationDefaultAccuracyReduced` で許可画面の初期値もおおよその位置にします。許可を取り終えてからの流れは macOS と同じクレートに置きます。

## 制約と見直す条件

Web のアプリは自分でブラウザの API を呼び出すこともできます。SDK は信頼するアプリのための補助で、同じ JS 実行環境の任意のコードを隔離する機能は持ちません。より詳しい位置、連続測位、背面での測位を導入する場合、目的の提示、利用者の選択、停止手段、保存期間、個別の OS 権限を再検討します。

[API と試し方](../api/location.md) ・ [アプリ例](../../examples/location/src/App.tsx)
