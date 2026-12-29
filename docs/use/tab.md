# Tab

画面の上 (または下) に置く普通のタブです。`Tab.View` の中に `Tab.Item` を並べます。

```tsx
import { Tab, Text } from "ruvo";

export default function App() {
	return (
		<Tab.View options={{ appearance: "underline" }}>
			<Tab.Item title="新着">
				<Text>新着の内容</Text>
			</Tab.Item>
			<Tab.Item title="人気">
				<Text>人気の内容</Text>
			</Tab.Item>
		</Tab.View>
	);
}
```

項目の属性 (`title`、`icon`、`badge`、`disabled`、`component` など) は [BottomTab](bottom-tab.md) と同じです。`value`、`defaultValue`、`onChange`、`animation`、`animationDuration` も同じように使えます。

| `options` | 意味 |
|---|---|
| `position` | `"top"` (省略時) か `"bottom"` |
| `appearance` | 下線の `"underline"` (省略時) か、丸く塗る `"pill"` |
| `scrollable` | 見出しが多いとき横にスクロールする |
| `tint` | 選んだ見出しの色 |

見た目は CSS の `.ruvo-top-bar`、`.ruvo-top-tab`、`.ruvo-checked` で変えられます。左右のスワイプでの切り替えはありません。

## Tabs からの書き換え

`Tabs` は非推奨です。`items` の 1 つずつを `Tab.Item` にし、内容はその子に書きます。`value` と `onChange` はそのまま使えます。

```tsx
import { Tab, Text, state } from "ruvo";

const tab = state("home");

export default function App() {
	return (
		<Tab.View value={tab.value} onChange={(next) => (tab.value = next)}>
			<Tab.Item name="home" title="ホーム">
				<Text>ホームの内容</Text>
			</Tab.Item>
			<Tab.Item name="settings" title="設定">
				<Text>設定の内容</Text>
			</Tab.Item>
		</Tab.View>
	);
}
```
