# Pager

横に払ってめくるページです。子の一つずつが、枠と同じ幅のページになります。今のページはアプリが持ちます。

```tsx
import { Pager, Text, View, state } from "ruvo";

const page = state(0);

export default function App() {
	return (
		<Pager
			index={page.value}
			indicator
			style={{ height: 240 }}
			onChange={(next) => (page.value = next)}
		>
			<View><Text>はじめに</Text></View>
			<View><Text>使い方</Text></View>
		</Pager>
	);
}
```

[View の props](view.md) も使えます。

## Props

### `index`

今のページ。0 から数えます。変えると、そのページへ動きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `indicator`

下にページの点を出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `indicatorColor`

今のページの点の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `onChange`

利用者がめくったページを、そのページで止まってから受け取ります。`index` を変えなければ、元のページに戻ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(index: number) => void` | なし | すべて |

### `swipeEnabled`

`false` で、指ではめくれなくします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

## 制限

すべてのページを作ります。数の多い一覧には [VirtualList](virtual-list.md) を使ってください。
