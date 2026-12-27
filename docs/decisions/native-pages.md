# 036 Web ページ、地図、PDF、サインイン

状態: 採用。Apple 向けの Swift は構文だけを調べ、コンパイルと実機での確認が残っています。Android は `WebView` と PDF を実装し、代わりの WebView と PDF 描画を使う JVM のテストまで確かめました。APK と実機は未確認です。

## 背景と課題

Web のページ、地図、PDF、Apple のサインインのボタンは、OS の部品でなければ作れません。使わないアプリに WebKit などを入れず、中身が外から来るものを安全に見せる必要があります。

## 決定

- **重ね方**: `OverlayContent::Native` を使います。機能の名前は `webView` `map` `pdf` `quickLook` `appleSignIn` です。
- **組み込み**: 部品ごとに読み込み先を分け、アプリが読み込んだものの Swift だけを組み込みます。`ruvo` からまとめて読み込めるようにすると使わない機能まで入るため、`index.ts` には足しません。
- **行き先の判断は二段**: `allowedHosts` はホストがその場で判断します。`allowsLink` は番号を付けて JS に聞き、10 秒返事がなければ断ります。JS を待つ間も画面は止めません。
- **`http://`**: `allowHttp` の値は Engine が属性の外側に付けます。アプリの JS からは変えられません。
- **大きな中身**: PDF とプレビューの中身は属性に入れず、一度だけ手続きで渡します。上限は 8 MiB です。属性は表示のたびに比べるので、1 MiB までにします。
- **位置**: 地図は許可を求めません。`ruvo/location` を使うアプリだけに、今の位置を出すコードを入れます。
- **Web**: `iframe` で表示します。アプリと同じ origin のページには `allow-same-origin` を付けません。付けると、ページが自分で `sandbox` を外せます。PDF は `sandbox` があると表示されないので付けません。
- **権限**: `com.apple.developer.applesignin` はプロファイルから読みます。CLI は足りないときに組み立てる前に止めます。使わないアプリから権限を外すことはしません。自分の Swift で使うアプリを壊すためです。
- **開発用アプリ**: Info.plist への申告、利用目的の説明、開発者ごとの権限のどれも要らない機能だけを入れます。CLI は、プロジェクトが使う機能が変わると開発用アプリを作り直します。

## ホストとの受け渡し

属性は `{"instance":番号,"props":{…}}`、イベントは `v{番号}_{名前}` で渡します。`allowHttp` は `instance` と並びます。失敗は `DeviceError.code` と同じ文字列です。ない値は `null` です。

| 機能 | 属性 | イベント | 手続き |
|---|---|---|---|
| `webView` | `view` `src` `html` `allowedHosts` `asks` | `ready` `loadStart{url}` `load{url,title}` `error` `navigate{url,title,canGoBack,canGoForward}` `message{data,origin}` `link{token,url}` | `goBack` `goForward` `reload` `stop` (`{view}`)、`evaluate{view,code}`、`decide{view,token,allow}` |
| `map` | `region` `camera{latitude,longitude,zoom}` `markers` `polylines` `mapType` `showsUserLocation` `interactive` | `regionChange` `markerPress` `press` | なし |
| `pdf` | `url` `document` `page` `scale` | `load{pages}` `error` `pageChange` | `store{document,data}` `release{document}` |
| `quickLook` | なし | なし | `open{name,title,data}` |
| `appleSignIn` | `scopes` `nonce` `type` `variant` `radius` `disabled` | `signIn` `error` | `signIn{scopes,nonce}` `state{user}` |

- `message` の `data` は JSON の文字列です。イベントは 64 KiB までで、超えたものは捨てます。
- `store` と `open` の `data` は Base64 です。

## 制約

- Windows と Linux は `fallback` を表示します。Web の地図はありません。
- Android の OS に地図の部品はなく、外部のライブラリを入れない方針なので、地図は `fallback` を表示します。
- Android の PDF は、OS の描画機能が画像しか返さないので、文字の選択とリンクがありません。
- プレビューは中身を読んでから開くので、「押下の中か」は SDK だけが確かめます。

## 見直す条件

WebView2 を小さな追加の容量で重ねられるようになったとき、または 8 MiB を超えるファイルをそのまま渡す必要が出たときに見直します。

[Swift](../../crates/ruvo-native-apple/swift/WebView.swift) ・ [Android](../../crates/ruvo-shell-android/pages/WebPages.java) ・ [組み込み](../../crates/ruvo-cli/src/platform/apple_native.rs) ・ [SDK](../../packages/ruvo/src/components/web-view.ts)
