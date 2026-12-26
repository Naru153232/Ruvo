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

## OS ごとに変える

`ios`、`android`、`macos`、`windows`、`linux`、`web` の欄の `icon` は、その対象だけで共通の `icon` より優先します。

```ts
export default defineConfig({
	icon: "icon.png",
	ios: { icon: "icon-ios.png" },
	android: { icon: "icon-android.png" },
});
```

`ruvo dev` の開発用アプリには反映しません。

## アプリ内から切り替える (iOS、Android)

別のアイコンを `alternateIcons` に名前つきで書き、`System.setAppIcon` で切り替えます。`ios` や `android` の欄にも書けます。

```ts
export default defineConfig({
	icon: "icon.png",
	alternateIcons: { dark: "icon-dark.png", gold: "icon-gold.png" },
});
```

```tsx
import { Button, Text, View } from "ruvo";
import { useEffect, useState } from "ruvo/state";
import { System } from "ruvo/system";

export default function App() {
	const [supported, setSupported] = useState(false);

	useEffect(() => {
		System.appIcon().then((icon) => setSupported(icon.supported));
	}, []);

	return (
		<View>
			{supported ? (
				<View>
					<Button onClick={() => System.setAppIcon("dark")}><Text>暗い色</Text></Button>
					<Button onClick={() => System.setAppIcon(null)}><Text>元に戻す</Text></Button>
				</View>
			) : (
				<Text>この端末ではアイコンを変えられません</Text>
			)}
		</View>
	);
}
```

- macOS、Windows、Linux、Web では `supported` が `false` で、`setAppIcon` は失敗します。
- 確認は `ruvo build` で作ったアプリで行います。開発用アプリには別のアイコンが入りません。
- iOS は切り替えたときに OS の通知が出ます。`--release` では、別のアイコンも透過のない PNG にします。
- Android は切り替えの反映に少し時間がかかり、端末のホーム画面によってはショートカットが消えることがあります。

## 制限

- 角丸や余白は付けません。画像をそのまま縮小します。
- 実機での表示と切り替えは確認していません。
