# アプリの ID と署名

`ruvo init` は、次の `ruvo.config.ts` を作ります。どの項目も省略できます。すでにあるファイルは変えません。

```ts
import { defineConfig } from "ruvo/config";

export default defineConfig({
	appId: "com.ruvo.myapp",
	name: "my-app",
	version: "0.1.0",
});
```

`appId` は iOS、Android、Windows、macOS で共通の ID です。初めはフォルダー名から作るので、公開する前に自分のドメインを逆順にした形へ変えてください。省略すると、手元で試すための ID になります。

## 対象ごとの欄

`ios`、`android`、`macos`、`windows`、`linux`、`web` の欄に書いた値は、その対象だけで共通の値より優先します。型があるので、エディターで補完が出ます。

```ts
export default defineConfig({
	appId: "com.example.myapp",
	version: "1.2.0",
	buildNumber: 5,
	ios: {
		buildNumber: 7,
		orientation: "portrait",
		permissions: { camera: "書類を撮影するために使います。" },
		infoPlist: { NSMicrophoneUsageDescription: "音声メモを録音するために使います。" },
	},
	android: {
		appId: "com.example.myapp.droid",
		usesPermissions: ["android.permission.VIBRATE"],
		metaData: { "com.example.API_ID": "abc" },
	},
	web: { lang: "ja", description: "メモアプリ", themeColor: "#112233" },
});
```

| 欄 | 書ける項目 |
|---|---|
| どの欄も | `appId`、`name`、`version`、`buildNumber`、`icon` |
| `ios` | `splash`、`orientation`、`signing`、`permissions`、`infoPlist`、`widgetBundleId`、`resources`、`sharedUserDefaults`、`appAttest`、[`release`](release.md#開発と配布で設定を分ける) |
| `android` | `splash`、`orientation`、`signing`、`usesPermissions`、`metaData` |
| `macos` | `signing`、`permissions`、`infoPlist` |
| `windows` | `signing` |
| `web` | `base`、`lang`、`description`、`themeColor` |

`web.base` は、配布版を置く URL のパスです。省略すると `/` (ドメインの直下) で、`https://example.com/app/` のようなサブフォルダーに置くときは `"/app/"` と書きます。`"./"` にすると、置き場所を問わない相対パスになりますが、深い URL を直接開くと読み込めません。

`/demo/button` のようなパスで直接開くと、`#/demo/button` の画面になります。そのためにはサーバーが、ファイルのないパスにも `index.html` を返すように設定してください (`ruvo dev web` は自動で返します)。

`linux` は共通の項目だけです。`ios` と `android` には [`alternateIcons`](app-icon.md) も書けます。

`version` は利用者に見せる版、`buildNumber` はストアと OS が比べる通し番号です。

`ruvo build` は、そのたびに設定から Info.plist とマニフェストを作り直します。使わない機能の権限と説明、設定から消した項目は残りません。`ruvo dev` は、設定を変えたら起動し直してください。開発用アプリに反映するのは、iOS と macOS の `infoPlist`、許可の説明、`ios.orientation` だけです。

## 署名

署名の指定を書かなければ、手元で試すための署名だけになります (iOS シミュレーターと macOS はアドホック署名、Android はテスト鍵、Windows は署名なし)。

```ts
export default defineConfig({
	appId: "com.example.myapp",
	signing: {
		android: { keystore: "upload.jks", keyAlias: "upload" },
		ios: { identity: "Apple Distribution: ...", provisioningProfile: "app.mobileprovision" },
		macos: { identity: "Developer ID Application: ..." },
		windows: { thumbprint: "..." },
	},
});
```

| 対象 | 使うコマンド | 環境変数 (設定より優先) |
|---|---|---|
| Android、iOS | `ruvo build <対象> --release` ([手順](release.md)) | [release.md](release.md) の表 |
| macOS | `ruvo build macos` | `RUVO_MACOS_IDENTITY` |
| Windows | `ruvo build windows` | `RUVO_WINDOWS_THUMBPRINT` |

- macOS はキーチェーンの証明書を使い、hardened runtime と日時の証明を付けます。権限は、アプリの利用目的の文に合わせて自動で付けます。
- Windows は証明書ストアの証明書を拇印で選びます。`signtool` (Windows SDK) を PATH に置くか、場所を `RUVO_SIGNTOOL` に指定します。日時の証明には `timestamp.digicert.com` へ接続します。
- 合言葉は設定に書きません。
- iOS と Android の `--release` は、指定がなければ自動で署名します ([手順](release.md))。

## 制限

- macOS の公証 (`notarytool`) とインストーラーの作成は行いません。
