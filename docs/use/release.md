# ストアに提出するファイルを作る

```sh
ruvo build android --release   # dist/android/Ruvo.aab
ruvo build ios --release       # dist/ios/Ruvo.ipa (macOS で実行)
```

`ruvo.config.ts` にアプリ専用の `appId` が必要です（[アプリの ID と署名](app-signing.md)）。提出のたびに `buildNumber` を増やします。署名の鍵は自分で用意します。`optimize: "debug"` は指定できません。

## Android

[bundletool](https://developer.android.com/tools/bundletool) を入れ、jar の場所を `RUVO_BUNDLETOOL` に指定するか、`bundletool` コマンドを使えるようにします。出力は arm64 の AAB です。

| 環境変数 | ruvo.config.ts | 内容 |
|---|---|---|
| `RUVO_ANDROID_KEYSTORE` | `signing.android.keystore` | アップロード鍵のキーストア |
| `RUVO_ANDROID_KEY_ALIAS` | `signing.android.keyAlias` | 鍵の名前 |
| `RUVO_ANDROID_KEYSTORE_PASSWORD` | なし | キーストアの合言葉 |
| `RUVO_ANDROID_KEY_PASSWORD` | なし | 鍵の合言葉 (同じなら省略) |

## iOS

Apple の配布用の証明書をキーチェーンに入れ、App Store 用のプロビジョニングプロファイルをダウンロードします。権限 (プッシュ通知の `aps-environment` など) は、プロファイルの内容を使います。`rustup target add aarch64-apple-ios` はリポジトリの中で実行してください。

| 環境変数 | ruvo.config.ts | 内容 |
|---|---|---|
| `RUVO_IOS_IDENTITY` | `signing.ios.identity` | 証明書の名前 (`Apple Distribution: ...`) |
| `RUVO_IOS_PROVISIONING_PROFILE` | `signing.ios.provisioningProfile` | `.mobileprovision` の場所 |
| `RUVO_IOS_WIDGET_PROVISIONING_PROFILE` | `signing.ios.widgetProvisioningProfile` | 拡張機能用。ウィジェットかライブアクティビティを使うときだけ |

`icon` (1024 画素の透過のない PNG) が必須です。

ウィジェットとライブアクティビティを使うときは、Apple の開発者サイトで `<appId>.widgets` の App ID を追加し、そのプロファイルを指定します。ウィジェットには App Group も必要です。同じグループをアプリと拡張機能の両方の App ID に割り当ててから、プロファイルを作り直してください。CLI はプロファイルから App Group を読むので、名前の指定はいりません。

環境変数は設定より優先します。相対パスはプロジェクトから数えます。合言葉は設定に書けず、CLI は引数にも出力にも出しません。鍵とプロファイルはリポジトリに入れないでください。

## 制限

- 実際の鍵と実機では一度も試していません。ビルドとテストもしていません。
- Android は arm64 だけです。
- ストアの掲載情報、プライバシーの申告、暗号の輸出の申告は各ストアの画面で行います。
