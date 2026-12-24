# 端末ごとに切り替える

実行中の OS を調べて、処理や見た目を切り替えます。

## TypeScript

```tsx
import { OS, Platform, Text, View } from "velix";

export default function App() {
	const label = Platform.select({
		[OS.MacOS]: "Mac",
		[OS.Windows]: "Windows",
		mobile: "スマートフォンかタブレット",
		default: "その他",
	});

	return (
		<View>
			<Text>{label}</Text>
			{Platform.os === OS.IOS ? <Text>iPhone か iPad</Text> : null}
		</View>
	);
}
```

| 呼び出し | 結果 |
|---|---|
| `Platform.os` | `OS.MacOS`、`OS.IOS`、`OS.Android`、`OS.Windows`、`OS.Linux`、`OS.Web`、`OS.Headless`、`OS.Unknown` |
| `Platform.isMobile` | iOS か Android |
| `Platform.isDesktop` | macOS、Windows、Linux |
| `Platform.select({...})` | OS の指定、`mobile` / `desktop`、`default` の順に選んだ値 |

`OS` は enum と同じように `OS.MacOS` の形で使い、型の名前としても書けます。

ブラウザで開いた場合は、Mac でも iPhone でも `OS.Web` です。iPadOS は `OS.IOS` です。

## CSS の条件

`@media (platform: 名前)` の中は、その端末だけに当たります。名前は `ios`、`android`、`macos`、`windows`、`linux`、`web`、`headless` と、まとめ指定の `mobile`、`desktop` です。横幅などの条件と組み合わせられます。

```css
.container {
	padding: 16px;
}

@media (platform: desktop) and (min-width: 800px) {
	.container {
		padding: 32px;
	}
}
```

## CSS ファイルを分ける

元の CSS の隣に、端末の名前を付けたファイルを置くと、その端末だけで後から重ねて読み込みます。import は元のファイルだけで足ります。

| 元のファイル | 端末別のファイル |
|---|---|
| `App.css` | `App.ios.css`、`App.desktop.css` など |
| `App.module.css` | `App.ios.module.css`、`App.desktop.module.css` など |

```tsx
import styles from "./App.module.css";

<View className={styles.container} />;
```

- 使える名前は `mobile`、`desktop`、`ios`、`android`、`macos`、`windows`、`linux`、`web` です。`mobile` と `desktop` を先に重ね、OS の名前の指定を優先します。
- 端末別のファイルには、変えたい指定だけを書きます。
- 端末別のファイルでは `@import` を使えません。`@keyframes` は条件に関係なく有効になるので、元のファイルに書いてください。
