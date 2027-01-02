# ストアに提出するファイルを作る

```sh
ruvo build android --release   # dist/android/Ruvo.aab
ruvo build ios --release       # dist/ios/Ruvo.ipa (macOS で実行)
```

`ruvo.config.ts` にアプリ専用の `appId` が必要です（[アプリの ID と署名](app-signing.md)）。提出のたびに `buildNumber` を増やします (iOS を `--submit` で送ると、使用済みの番号は Xcode が繰り上げます)。`optimize: "debug"` は指定できません。

署名の指定がなくても作れます。`--submit` を付けると、作った後にストアへ送ります。

```sh
ruvo build ios --release --submit       # App Store Connect (TestFlight) へ
ruvo build android --release --submit   # Google Play の internal トラックへ (--track で変更)
```

一度入力した値は `~/.ruvo` (`RUVO_HOME`) に覚え、次からは尋ねません。端末でない場合と `--json` では尋ねず、足りない値を知らせて止まります。

## iOS

`signing.ios.identity` と `provisioningProfile` を書かなければ、Xcode の自動署名になります。証明書、本体と拡張機能の App ID、App Group (`group.<appId>`)、プロビジョニングプロファイルは Xcode が作ります。ウィジェットとライブアクティビティも追加の指定は要りません。

### 開発と配布で設定を分ける

`ruvo build ios --release` は署名を決める前に `ios.release` を `ios` に重ねます。`ruvo dev`、通常の `ruvo build ios`、開発用の `--install` には適用しません。両方の設定の書き方を検査します。配布専用のリソースは配布時にだけ読み込みます。

```ts
export default defineConfig({
	icon: "icon.png",
	ios: {
		appId: "com.example.app.dev",
		release: {
			appId: "com.example.app",
			widgetBundleId: "com.example.app.widget",
			buildNumber: 42,
			resources: ["assets/Settings.plist", "assets/ExampleResources.bundle"],
			infoPlist: {
				UIDeviceFamily: [1],
				MinimumOSVersion: "16.4",
				CFBundleURLTypes: [{ CFBundleURLSchemes: ["exampleapp"] }],
			},
		},
	},
});
```

- `ios.release` にも `ios` と同じ項目を書けます。`infoPlist`、`signing`、`permissions` は直下のキーごとに、それ以外は配列を含め指定した項目ごとに置き換えます。署名の環境変数は設定ファイルより優先します。
- `widgetBundleId` は本体の ID とピリオドで始まる完全な ID です。既定は `<appId>.widgets` です。既存の拡張機能を引き継ぐ場合は、自動署名を実行する前に配布済みの ID と一致させてください。共有先は拡張機能の末尾に依存しません。
- `resources` はプロジェクトからの相対パスです。データファイルと `.bundle` ディレクトリを署名前に本体直下に同じ名前で置きます。バンドル内の `PrivacyInfo.xcprivacy` も含めます。リンクや既存ファイルへの上書きはできません。公開してよいファイルだけを指定してください。
- `infoPlist` は文字列、数値、真偽値、配列、辞書を組み合わせられます。`CFBundleURLTypes` は `links` の未登録スキームと合わせます。ほかの `CFBundle` 項目は Ruvo が設定します。`UIDeviceFamily` は iPhone が 1、iPad が 2、既定は両方です。`MinimumOSVersion` は 15.0 以上の主版と副版で指定します。拡張機能には最低 16.0、ライブアクティビティには最低 16.2 を使います。
- 本体が App Group の UserDefaults を使う場合は `sharedUserDefaults: true` で本体の利用理由に [1C8F.1](https://developer.apple.com/documentation/bundleresources/app-privacy-configuration/nsprivacyaccessedapitypes/nsprivacyaccessedapitype) を追加します。権限は別途必要です。標準のウィジェットはファイルを共有します。
- 本体の配布署名に [App Attest](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.devicecheck.appattest-environment) を含めるには `appAttest: true` を指定します。自動署名では `production` を要求し、手動署名ではプロファイルの値を確認します。

### 配布の準備

必要なものは次のとおりです。`icon` (1024 画素の透過のない PNG) は必須です。

1. Apple Developer Program への登録。
2. Xcode の Settings > Accounts でのログイン (一度だけ)。まだならコマンドが Xcode を開いて待ちます。合言葉と確認コードは Xcode に入力し、Ruvo は扱いません。
3. 送る場合は、App Store Connect で同じ `appId` のアプリを先に作ること。

```ts
export default defineConfig({
	appId: "com.example.myapp",
	icon: "icon.png",
	signing: { ios: { appleId: "you@example.com" } },
});
```

`appleId` は省略できます。チームが複数あると番号で尋ねます。`teamId` を書けば尋ねません。Xcode にログインできない環境では、App Store Connect の API キーを指定します。

| 環境変数 | ruvo.config.ts | 内容 |
|---|---|---|
| `RUVO_APPLE_ID` | `signing.ios.appleId` | アカウントのメールアドレス |
| `RUVO_APPLE_TEAM_ID` | `signing.ios.teamId` | チーム ID |
| `RUVO_ASC_KEY_PATH` | `signing.ios.apiKey` | API キー (.p8) の場所 |
| `RUVO_ASC_KEY_ID` | `signing.ios.apiKeyId` | キー ID |
| `RUVO_ASC_ISSUER_ID` | `signing.ios.apiIssuerId` | Issuer ID |

App Group の登録に失敗した場合は、Apple の開発者サイトで `group.<appId>` を作り、両方の App ID に割り当ててから、もう一度実行してください。

自分の証明書とプロファイルで署名する場合は、次を指定します。権限はプロファイルの内容を使います。拡張機能にはその ID 用のプロファイル、ウィジェットには本体と共通の App Group が必要です。

| 環境変数 | ruvo.config.ts | 内容 |
|---|---|---|
| `RUVO_IOS_IDENTITY` | `signing.ios.identity` | 証明書の名前 (`Apple Distribution: ...`) |
| `RUVO_IOS_PROVISIONING_PROFILE` | `signing.ios.provisioningProfile` | `.mobileprovision` の場所 |
| `RUVO_IOS_WIDGET_PROVISIONING_PROFILE` | `signing.ios.widgetProvisioningProfile` | 拡張機能用。ウィジェットかライブアクティビティを使うときだけ |

次のコマンドは、リポジトリの中で実行してください。

```sh
rustup target add aarch64-apple-ios
```

## Android

[bundletool](https://developer.android.com/tools/bundletool) を入れ、jar の場所を `RUVO_BUNDLETOOL` に指定するか、`bundletool` コマンドを使えるようにします。出力は arm64 の AAB です。

`signing.android.keystore` を書かなければ、アップロード鍵を `~/.ruvo/signing/<appId>` に一度だけ作ります。**このフォルダーは控えてください。** 更新には同じ鍵が必要です。すでに公開したアプリは、その鍵を指定します。

| 環境変数 | ruvo.config.ts | 内容 |
|---|---|---|
| `RUVO_ANDROID_KEYSTORE` | `signing.android.keystore` | 自分のアップロード鍵のキーストア |
| `RUVO_ANDROID_KEY_ALIAS` | `signing.android.keyAlias` | 鍵の名前 |
| `RUVO_ANDROID_KEYSTORE_PASSWORD` | なし | キーストアの合言葉。なければ一度だけ尋ねて覚えます |
| `RUVO_ANDROID_KEY_PASSWORD` | なし | 鍵の合言葉 (同じなら省略) |
| `RUVO_PLAY_SERVICE_ACCOUNT` | `signing.android.serviceAccount` | `--submit` で使うサービスアカウントの JSON |

送るには、Play Console でアプリを先に作り、[サービスアカウント](https://developers.google.com/android-publisher/getting_started)にリリースの権限を付けます。Google が最初の 1 回を受け付けない場合は、その AAB を Play Console の画面から送ってください。`buildNumber` は提出のたびに増やします。

環境変数は設定より優先します。相対パスはプロジェクトから数えます。合言葉は設定に書けず、CLI は引数にも出力にも出しません。鍵、API キー、サービスアカウントの JSON、プロファイルはリポジトリに入れないでください。

## Windows と Linux、macOS

```sh
ruvo build windows   # dist/windows (Windows で実行)
ruvo build linux     # dist/linux (Linux で実行)
ruvo build macos     # dist/macos/Ruvo.app (macOS で実行)
```

Windows と macOS の署名は [アプリの ID と署名](app-signing.md#署名) の指定を使います。指定がなければ Windows は署名なし、macOS はアドホック署名です。Linux には署名の仕組みがありません。どれもストアへの提出、インストーラーの作成、公証は行いません。確認した範囲は [環境別の対応状況](../platform-support.md#署名と配布) にあります。

## 配布物の中身

配布したアプリは、受け取った人が解析できます。圧縮、記号の除去、署名のどれも、中の文字列を秘密にはしません。

| 手段 | できること | できないこと |
|---|---|---|
| 署名 | 配布元と、配布後に改ざんされていないことを OS が確かめる | 中身を隠す。Web と Linux のフォルダー形式には署名がない |
| 圧縮、記号の除去 | 大きさと、解析の手がかりを減らす | 逆コンパイルを防ぐ |
| [秘密をサーバーに置く](credentials.md) | 共通のキーを利用者に渡さない | 利用者自身のトークンを、本人の端末から隠す |

課金や権限の判断は、アプリだけで済ませずサーバーでも確かめてください。`--optimize debug` の版は記号と絶対パスを含むので配らないでください。

## 不具合の位置を調べる

`--symbols` を付けると、配布物とは別のフォルダーに、JS の位置を元のファイルと行に戻す対応表と、どの配布物のものかを確かめる一覧を作ります。

```sh
ruvo build web --symbols dist/web-symbols
```

| ファイル | 内容 |
|---|---|
| `application.js.map` | ソースマップ。ファイル名と行を含み、ソースの中身は含まない |
| `build.json` | 対象、アプリの版、`buildNumber`、Ruvo の版、配布した全ファイルの大きさと SHA-256 |

**このフォルダーは公開せず、** 配布した版ごとに保管します。調べるときは、手元の配布物の SHA-256 が `build.json` と同じことを確かめてから、一般のソースマップの道具で行を引きます。`dist/` をまるごと公開している場合は、`dist` の外を指定してください。Rust、Swift、C++ の記号は保管しません。

## 制限

- Android は arm64 だけです。
- `--submit` はビルドを送るところまでです。審査への提出、掲載情報、プライバシーの申告、暗号の輸出の申告は各ストアの画面で行います。
