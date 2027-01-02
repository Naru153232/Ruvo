# ruvo.config.ts

設定ファイルの作成は任意です。`tsconfig.json` と同じ場所に置きます。`check`、`lint`、`dev`、`build`、`test`、`inspect`、`benchmark` で設定を検査します。変更後は開発コマンドを起動し直してください。

```ts
/** サンプルアプリの設定。 */
import { defineConfig } from "ruvo/config";

export default defineConfig({
	name: "カウンター",
	version: "1.0.0",
	publicEnv: [],
	secretEnv: [],
	ios: { appId: "com.example.counter" },
	android: { appId: "com.example.counter" },
	macos: { appId: "com.example.counter" },
	platforms: ["macos", "ios", "android", "web"],
	development: {
		hotReload: true,
		preserveState: true,
		openBrowser: true,
	},
	build: {
		optimize: "balanced",
		treeShaking: true,
		minify: true,
	},
});
```

## 以前の設定を移す

`ruvo check` で移行できる設定が見つかったら、`ruvo check --fix` で移せます。
`ruvo dev` の通常起動と `ruvo update` でも移行します。`--frozen` または環境変数
`CI`、`RUVO_NO_UPDATE`、`RUVO_NO_INSTALL` を指定した起動では自動で変更しません。
`ruvo check --json` では、移行が必要なら `configMigration` が `"available"`、
`--fix` で実行した場合は `"applied"` になります。

- 共通の `appId` は iOS、Android、macOS、Windows、Linux に、`signing.ios` は
  `ios.signing` など各 OS の欄に移します。以前の共通指定も引き続き読めます。
- `alternateIcons` と `splash` は iOS と Android、`infoPlist` と
  `permissions.messages` は iOS と macOS に移します。後者の移行先は
  `ios.permissions`、`macos.permissions` です。
- 各 OS に指定した値が優先されます。上書きされていた共通値はコメントに残します。
  コメントの位置や字下げは変わることがあります。すでに移行済みなら書き込みません。
- `publicEnv` と `secretEnv` は登録を保持し、省略されたリストにだけ `[]` を補います。
  詳しくは[公開設定の移行](../use/public-env.md)を参照してください。

## 値の意味

| 項目 | 省略時 | 用途 |
|---|---|---|
| `name` | Ruvo | 配布版のアプリ名、Web のタイトル。前後の空白や制御文字を除く 1〜60 字 |
| `permissions.location` | なし | 指定しなくても、位置の SDK を使えば同梱版に[概算の位置](location.md)の権限を書く。`"approximate"` を指定するときはアプリ専用の `appId` が必要 |
| `permissions.messages` | 既定の日本語 | iOS と macOS の許可の画面に出す説明。[権限の設定](../use/permissions.md) |
| `buildNumber` | 1 | [ストアに送る版](../use/release.md)の通し番号 |
| `signing` | なし | `--release` の署名の鍵と証明書の指定。合言葉は環境変数で渡す |
| `links` | なし | iOS、macOS、Android の同梱版を開ける[リンクの接頭辞](router.md#os-のリンクからアプリを開く)。例は `["myapp://library"]`。アプリ専用の `appId` が必要 |
| `version` | 0.1.0 | Apple の短縮版番号と Android の versionName。0 を除き先頭ゼロのない 3 組の数字 |
| `icon` | 各 OS の標準 | 配布版のアイコン。プロジェクト内の正方形の PNG（192 画素以上、1024 を推奨）。macOS、iOS、Android に使う |
| `splash` | 空の起動画面 | iOS と Android の起動画面。`image` はプロジェクト内の PNG で 3 倍の解像度として中央に置く。`backgroundColor` は `#RRGGBB`（省略時は白）。Android 12 以降は画像が OS の起動画面の丸い枠に収まるので、余白を持たせる |
| `widgets` | なし | Android、iOS、macOS の同梱版の[ウィジェット](../use/widgets.md)。`Widgets.update()` で中身を送るものの `name`、`title`、`size` の一覧。`<WidgetElement>` で定義したものは書かない |
| `publicEnv` | `[]` | アプリに入れてよい[公開設定](../use/public-env.md)の名前。値は `.env` と環境変数から読む |
| `secretEnv` | `[]` | [既存アプリの移行](../use/public-env.md#以前のアプリの移行)で従来の公開用の名前を使う場合に登録する。値は配布物に入る |
| `allowHttp` | false | true で、暗号化しない [`http://` と `ws://` の通信](../use/network.md#http-で通信する)を許す |
| `remoteImages` | 自動 | 配布版に外部[画像](../use/image.md)の取得と展開を含めるかを指定。通信 API や同梱の画像形式は独立して選択 |
| `appId` | dev.ruvo.app.local、macOS は末尾に .macos | Apple と Android の識別子。英字で始まる英数字の区間を 2 個以上、ピリオドでつなぐ。開発ホストの ID は予約済み |
| `platforms` | 全対象 | `dev` と `build` の対象を制限する。省略時の起動対象は Mac なら macOS、ほかは Web。対象外ならリスト先頭を使う |
| `development.hotReload` | true | false で保存の監視を停止する。初回の変換と接続は行う |
| `development.preserveState` | true | false でスクリプト更新時にアプリを再評価し、コンポーネントの状態を作り直す。CSS 単独では維持する |
| `development.openBrowser` | true | false で Web の URL だけを表示する。`--browser` と `--no-open` の指定が優先 |
| `build.optimize` | balanced | Rust の最適化設定を選ぶ。`debug`、`size`、`speed` も指定可能。`debug` は記号を残し、JS、CSS、画像を縮めない。`--optimize` が優先 |
| `build.treeShaking` | true | JS の到達しないモジュールを外す。解析できない参照がある場合は残す。関数ごとの削除は今後の課題 |
| `build.minify` | true | 同梱する JS と CSS のコメントや余分な空白を削減する。JS の変数名と CSS の値は書き換えない |

配布物のファイル名は `Ruvo.app`、`Ruvo.apk` のままです。開発時のホスト名と署名情報には上の値を適用しません。`platforms` に将来の対象を記述できても、未実装のホストは起動できません。

## 記述できる形式

`defineConfig` の例のほかに `export default { ... }` も使えます。CLI は構文木から文字列、真偽値、配列、オブジェクトを取り出します。ファイル内の関数、別モジュールの読み込み、環境変数、スプレッド、計算式は実行しません。重複キー、未知の項目、64 KiB を超える設定や外部へのリンクはエラーになります。

設定には名前だけを登録します。値はアプリを持つ人なら読めるので、接続先の URL のような[公開できる設定](../use/public-env.md)に限ります。秘密鍵、トークン、署名パスワードなどは登録しないでください。
