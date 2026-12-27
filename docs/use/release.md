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

Apple の配布用の証明書をキーチェーンに入れ、App Store 用のプロビジョニングプロファイルをダウンロードします。権限 (プッシュ通知の `aps-environment`、[Apple でサインイン](apple-sign-in.md)の `com.apple.developer.applesignin` など) は、プロファイルの内容を使います。次のコマンドは、リポジトリの中で実行してください。

```sh
rustup target add aarch64-apple-ios
```

| 環境変数 | ruvo.config.ts | 内容 |
|---|---|---|
| `RUVO_IOS_IDENTITY` | `signing.ios.identity` | 証明書の名前 (`Apple Distribution: ...`) |
| `RUVO_IOS_PROVISIONING_PROFILE` | `signing.ios.provisioningProfile` | `.mobileprovision` の場所 |
| `RUVO_IOS_WIDGET_PROVISIONING_PROFILE` | `signing.ios.widgetProvisioningProfile` | 拡張機能用。ウィジェットかライブアクティビティを使うときだけ |

`icon` (1024 画素の透過のない PNG) が必須です。

ウィジェットとライブアクティビティを使うときは、Apple の開発者サイトで `<appId>.widgets` の App ID を追加し、そのプロファイルを指定します。ウィジェットには App Group も必要です。同じグループをアプリと拡張機能の両方の App ID に割り当ててから、プロファイルを作り直してください。CLI はプロファイルから App Group を読むので、名前の指定はいりません。

環境変数は設定より優先します。相対パスはプロジェクトから数えます。合言葉は設定に書けず、CLI は引数にも出力にも出しません。鍵とプロファイルはリポジトリに入れないでください。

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
- ストアの掲載情報、プライバシーの申告、暗号の輸出の申告は各ストアの画面で行います。
