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

## 制限

- 本物の証明書では試していません。macOS の公証 (`notarytool`) とインストーラーの作成は行いません。
