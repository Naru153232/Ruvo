# 起動画面と最初に実行するファイル

読み込みが終わるまで `SplashView` を表示します。中身を書かなければ、アプリのアイコンを中央に置きます。

```tsx
import { SplashView, Text, View, state, useEffect, type JSXElement } from "ruvo";

export default function App(): JSXElement {
	const ready = state(false);

	useEffect(() => {
		// 設定の読み込みやログインの確認をここで行う。
		ready.value = true;
	}, []);

	if (!ready.value) {
		return <SplashView />;
	}

	return (
		<View>
			<Text>ホーム</Text>
		</View>
	);
}
```

自分の見た目にするときは、中身を書きます。

```tsx
<SplashView className="splash">
	<Image src={logo} alt="" />
	<Text>読み込み中</Text>
</SplashView>
```

`<Suspense fallback={<SplashView />}>` のように、読み込み中の表示にも使えます。

## Props

### `visible`

`false` にすると消えます。省略すると表示します。`<SplashView visible={!ready} />` と画面に重ねて使えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `className` `style`

見た目。指定すると `splash.backgroundColor` は使いません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` / `Style` | なし | すべて |

### `children`

中央に置くもの。省略するとアイコン、アイコンの指定がなければアプリ名。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

## 最初に実行するファイル

`ruvo init` は `src/index.ts` を作ります。`render` に部品を渡すと画面に出ます。Provider や最初の読み込みは `App.tsx` に書きます。

```ts
import { render } from "ruvo";

import App from "./App";

render(App);
```

どのファイルから始めるかは `ruvo.config.ts` の `entry` で指定します。

```ts
import { defineConfig } from "ruvo/config";

export default defineConfig({
	entry: "src/index.ts",
});
```

- 省略すると `src/App.tsx` の default export を表示します。これまでのアプリは変更しなくて動きます。
- コマンドの `--entry` は設定より優先します。
- `entry` を変えたら `ruvo dev` を起動し直します。

## OS の起動画面

アプリのコードが動く前は、OS の起動画面が出ます。iOS と Android の配布版 (`ruvo build`) だけです。`ruvo.config.ts` の `splash` がなければ、`icon` を白い背景の中央に置きます。

```ts
import { defineConfig } from "ruvo/config";

export default defineConfig({
	icon: "assets/icon.png",
	splash: { image: "assets/splash.png", backgroundColor: "#101828" },
});
```
