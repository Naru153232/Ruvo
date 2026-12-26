# 権限の設定

Info.plist や AndroidManifest.xml を編集する必要はありません。`ruvo build` が、アプリの import した SDK から必要な項目だけを書きます。

| 使う SDK | iOS / macOS に書く説明 | Android の権限 |
|---|---|---|
| `Camera` | カメラ | なし (標準のカメラアプリを使う) |
| `Location` | 位置情報 | `ACCESS_COARSE_LOCATION` |
| `Notifications` | なし | `POST_NOTIFICATIONS` |
| `Network`、`Audio`、`Video` | なし | `INTERNET` |
| `Biometrics` | Face ID (iOS) | `USE_BIOMETRIC` |
| `ruvo/contacts`、`ruvo/calendar` | 各機能 (iOS) | `READ_CONTACTS` `WRITE_CONTACTS` `READ_CALENDAR` `WRITE_CALENDAR` |
| `ruvo/motion` | 各機能 (iOS) | `ACTIVITY_RECOGNITION` |
| `ruvo/photos` | 各機能 (iOS / macOS) | なし |

Windows と Linux の配布版は、権限の申告がいらない実行ファイルです。

## 説明文を変える

審査では、何に使うかを具体的に書くことを求められます。公開する前に置き換えてください。

```ts
/** 許可の画面に出す説明を指定する。 */
import { defineConfig } from "ruvo/config";

export default defineConfig({
	appId: "com.example.travel",
	permissions: {
		messages: {
			camera: "旅の写真を撮るために使います。",
			location: "近くの観光地を表示するために使います。",
		},
	},
});
```

指定できる名前は `camera`、`location`、`faceId`、`contacts`、`calendar`、`reminders`、`photos`、`photosAdd`、`motion` です。

## 許可の画面が出るとき

許可を求める処理を書かなくても、機能を呼んだときに OS の画面が出ます。位置、カメラ、通知の投稿は、押下の処理の中で呼んでください。拒否されると `DeviceError` の `code` が `denied` になります。

## 制限

- `ruvo dev` の Android と iOS では位置を使えます。開発用アプリは共用なので、起動のたびに位置の許可を取り消します。macOS の開発版では使えません。
- `import * as device from "ruvo/device"` のように丸ごと読み込むと、使わない権限も入ります。名前を指定して読み込んでください。
- ストアに提出するファイルと署名は [release.md](release.md) を見てください。
