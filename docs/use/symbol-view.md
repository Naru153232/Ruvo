# SymbolView

iOS と macOS の SF Symbols の絵柄を、画面のどこにでも置けます。

```tsx
import { SymbolView, Text, View } from "ruvo";

export default function App() {
	return (
		<View style="padding: 16px; gap: 8px">
			<SymbolView name="house.fill" size={32} weight="light" color="#007aff" label="ホーム" fallback={<Text>⌂</Text>} />
		</View>
	);
}
```

## Props

### `name`

SF Symbols の名前。Apple の「SF Symbols」アプリで調べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `size`

縦横の大きさ。省略すると 24。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `24` | すべて |

### `color`

`#rrggbb`。省略すると CSS の文字の色。タブの `icon` では選択の色になる。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `weight`

`light` `regular` `medium` `semibold` `bold`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"light" \| "regular" \| "medium" \| "semibold" \| "bold"` | なし | すべて |

### `label`

読み上げる名前。省略すると飾り。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `fallback`

SF Symbols を使えない環境で表示するもの。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

## OS ごとの表示

- iOS と macOS だけが SF Symbols を表示します。`ruvo dev` でも表示します。Android、Web、Windows、Linux では `fallback` を表示します。指定がなければ、同じ大きさの空白です。どの環境でも出したい絵柄は、[npm のアイコン集](icon-libraries.md) などを `fallback` に渡します。`isSymbolAvailable()` で分かります。
- タブでは `icon={<SymbolView name="house" />}` のように渡せます。`NativeBottomTab` では `systemIcon` に名前を書きます。
- OS の部品は描画面の上に重なります。`appearance="glass"` の浮かぶタブバーの下までスクロールすると、絵柄がバーより手前に出ます。Modal などが重なる間は隠れます。
