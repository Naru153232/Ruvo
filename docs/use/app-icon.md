# アプリのアイコン

正方形の PNG を 1 枚用意して、`ruvo.config.ts` に書きます。192 画素以上が必要で、1024 画素をおすすめします。

```ts
export default defineConfig({
	appId: "com.example.myapp",
	icon: "icon.png",
});
```

`ruvo build` が、対象ごとの形を作ります。

| 対象 | 入る場所 |
|---|---|
| iOS、macOS | アプリのアイコン (`--release` の iOS は透過のない PNG が必要) |
| Android | ランチャーのアイコン |
| Windows | `Ruvo.exe` のアイコン、ウィンドウと通知領域 |
| Linux | `icon.png` とウィンドウ。`install.sh` を実行すると、アプリの一覧に登録する |
| Web | favicon、ホーム画面のアイコン、`manifest.webmanifest` |

対象ごとに変えるときは、`ios: { icon: "icon-ios.png" }` のように欄へ書きます。Linux には欄がないので、共通の `icon` を使います。`ruvo dev` の開発用アプリには反映しません。

## 制限

- 角丸や余白は付けません。画像をそのまま縮小します。
- Windows、macOS、iOS、Android の実機での表示は確認していません。
