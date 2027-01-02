# iOS の OS 固有の機能を TS から使う

連絡先、カレンダー、写真、センサー、ライブアクティビティ、アプリ内課金などは、機能ごとのモジュールから呼びます。どれも `DeviceTask` (中止できる Promise) を返し、失敗は `DeviceError.code` で見分けます。

| モジュール | 機能 | 使い方 |
|---|---|---|
| `ruvo/contacts` | 連絡先の検索、追加、更新、削除、選択画面 | [contacts.md](contacts.md) |
| `ruvo/calendar` | 予定とリマインダー | [calendar.md](calendar.md) |
| `ruvo/photos` | 写真への保存、写真の選択画面 | [photos.md](photos.md) |
| `ruvo/motion` | 加速度、ジャイロ、磁気、姿勢、気圧、歩数 | [motion.md](motion.md) |
| `ruvo/live-activities` | ロック画面と Dynamic Island のライブアクティビティ | [live-activities.md](live-activities.md) |
| `ruvo/purchases` | アプリ内課金 (StoreKit 2) | [purchases.md](purchases.md) |
| `ruvo/app-review` | App Store の評価の依頼 | [app-review.md](app-review.md) |
| `ruvo/system` | 電池、省電力、通信状態、明るさ、アイコン、設定画面 | [system.md](system.md) |
| `ruvo/background-tasks` | バックグラウンドでの更新と処理 | [background-tasks.md](background-tasks.md) |
| `ruvo/push` | リモート通知の端末トークン | [push.md](push.md) |

ウィジェットは [widgets.md](widgets.md)、ローカル通知は `ruvo/notifications`、位置、カメラ、生体認証、共有などは `ruvo/device` を使います。

## しくみ

- SDK は `["service", id, "native", 機能, 手続き, 引数の JSON]` を Engine に送ります。Engine は名前と大きさ (引数 64 KiB、結果 4 MiB) だけを確かめ、iOS ホストに渡します。
- 中身は `crates/ruvo-native-apple/swift` の Swift です。`ruvo build ios` は、アプリが import したモジュールの Swift だけを `libRuvoNative.dylib` にまとめ、Info.plist に利用目的の説明を書きます。
- センサーの値や購入の更新など、続けて届く値は `onNativeEvent` (各モジュールの `on...`) で受け取ります。
- OS の画面を開く手続き (連絡先と写真の選択、購入、復元、購読の管理、評価の依頼) は、押下の処理の中で最初の `await` より前に呼びます。

## 共通の失敗

| `DeviceError.code` | 意味 |
|---|---|
| `unavailable` | この端末、OS の版、ビルドでは使えない (Web、Android、開発用アプリなど) |
| `denied` | 許可がない。または押下の外で画面を開こうとした |
| `invalid` | 引数が不正 |
| `cancelled` | 利用者が画面を閉じた |
| `busy` | ほかの画面を開いている |
| `too_large` | 引数か結果が大きすぎる |

## 制限

- この表の機能は iOS 向けです。`ruvo/background-tasks` は Android、macOS、Windows、Linux でも、`ruvo/motion` と `ruvo/system` は Android (`ruvo/system` はデスクトップも) で一部が使えます。`ruvo/contacts`、`ruvo/calendar` (予定だけ)、`ruvo/photos` は Android でも使えます。まとめて受け取るには [events.md](events.md) を使います。ほかの環境では `isAvailable()` が false です。
- 表にない機能は、[自分で Swift、Java、Kotlin、C++ を書いて](native-code.md)呼べます。
- `ruvo dev ios` の開発用アプリには、この表のうち `ruvo/system` と `ruvo/app-review` だけが入ります。ほかは OS への申告か権限が要るため、`ruvo build ios` で使います。画面に置く [WebView](web-view.md)、[地図](map.md)、[PDF](pdf-view.md)、[プレビュー](preview.md)、[SF Symbols](symbol-view.md) は開発用アプリでも使えます。
- 提出用の IPA と、実機向けの App Group やプッシュ通知の権限は [リリースの手順](release.md) を参照してください。
- 利用目的の説明文は既定の日本語で、[`permissions.messages`](permissions.md) で置き換えられます。

## iOS アプリの Swift 拡張だけにフレームワークをリンクする

`RUVO_IOS_NATIVE_LINK` に JSON を指定します。配布用と開発用のアプリの Swift ライブラリにだけ適用され、WidgetKit と macOS には渡りません。複数の Swift ファイルはひとつのライブラリになるため、ファイル単位の指定はできません。

```sh
RUVO_IOS_NATIVE_LINK='{"defines":["USE_SAMPLE_KIT"],"frameworks":["sdk/ios-arm64-simulator/SampleKit.framework"],"objc":true}' ruvo build ios
```

- `frameworks` にはビルド先に合う静的な `.framework` ディレクトリを指定します。相対パスはアプリのルートから解決します。名前と同じバイナリが必要です。リソースの同梱は別途行います。
- `defines` は Swift の条件コンパイルの名前です。`objc` はリンカーに `-ObjC` を渡します。すべて省略できます。生のコマンドラインは受け付けません。
- 引数やフレームワークのファイルが変わると作り直します。全体に適用される `ADDITIONAL_SWIFT_DRIVER_FLAGS` は併用しないでください。

### 動的フレームワークを同梱する

`embedFrameworks` に対象の `.framework` を指定すると、リンクと同梱の両方を行います。同じライブラリを `frameworks` に重ねて指定する必要はありません。

```sh
RUVO_IOS_NATIVE_LINK='{"frameworks":["sdk/ios-arm64/StaticKit.framework"],"embedFrameworks":["sdk/Example.xcframework/ios-arm64/Example.framework"]}' ruvo build ios --release
```

- あらかじめ[配布元の署名](https://developer.apple.com/documentation/xcode/verifying-the-origin-of-your-xcframeworks)や公開されたチェックサムを確認してください。外側の `.xcframework` について、Ruvo は配布元の確認を代行しません。中の `.framework` は未署名でも使えます。
- 実機向けには iOS の arm64、シミュレーター向けにはその Mac に合う iOS Simulator 用のパスを指定します。Ruvo は対象 CPU、プラットフォーム、動的ライブラリの種類、Info.plist、読み込み名（例 `@rpath/Example.framework/Example`）を確認します。別の動的フレームワークも必要な場合は、依存先も配列に含めます。
- 本体の `Frameworks` に実行用のコピーを作ります。`Headers`、`PrivateHeaders`、`Modules`、元の署名用ファイルを除き、`PrivacyInfo.xcprivacy` やリソースを残します。リンクや入れ子のフレームワークは使えません。
- コピーは本体より先に署名します。自動署名ではアーカイブ書き出し時に配布用の署名を行います。元の SDK は変更しません。
