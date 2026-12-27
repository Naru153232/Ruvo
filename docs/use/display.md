# Avatar、Badge、Chip、Card、Accordion、FloatingButton、SearchBar

小さな表示と操作の部品です。どの OS でも Ruvo が描き、見た目は CSS で変えられます。`SearchBar` の消すボタンを押した後は、入力欄にフォーカスを戻します。

```tsx
import {
	Accordion, Avatar, Badge, Card, Chip, FloatingButton, SearchBar, Text, View, state,
} from "ruvo";

const word = state("");

export default function App() {
	return (
		<View>
			<SearchBar value={word.value} placeholder="探す" onChange={(next) => (word.value = next)} />
			<Badge value={3}><Avatar name="Ada Lovelace" /></Badge>
			<Chip label="野菜" selected onPress={() => {}} onRemove={() => {}} />
			<Card>
				<Accordion title="返品できますか"><Text>30 日以内なら返品できます。</Text></Accordion>
			</Card>
			<FloatingButton label="加える" onPress={() => {}} />
		</View>
	);
}
```

[View の props](view.md) も使えます。

## Props

### `color`

`Avatar`、`Badge`、`FloatingButton` の背景の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `defaultOpen`

`Accordion` が状態を持つときの、最初の状態。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `icon`

`Chip` と `FloatingButton` の絵柄。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `label`

`Chip` と `FloatingButton` の文字。`FloatingButton` で省略するときは `aria-label` を指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `max`

`Badge` で、これより大きい件数は `99+` のように出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `99` | すべて |

### `name`

`Avatar` の名前。画像がないか読めないときは頭文字を出し、読み上げにも使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `native`

`SearchBar` だけ。`true` にすると、OS の検索欄があればそれを使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `onCancel`

`SearchBar` に、やめるボタンを出します。押すと文字も消します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onChange`

`Accordion` は次の開閉の状態、`SearchBar` は編集後の文字を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(next) => void` | なし | すべて |

### `onRemove`

`Chip` に、取り除くボタンを出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onSearch`

`SearchBar` で、キーボードの検索キーを押すと呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `open`

`Accordion` の開閉の状態。省略すると部品が持ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

### `position`

`FloatingButton` の位置。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"bottom-right" \| "bottom-left" \| "bottom-center"` | `"bottom-right"` | すべて |

### `selected`

`Chip` を選んだ見た目にします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `size`

`Avatar` の一辺の長さ(px)。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `40` | すべて |

### `src`

`Avatar` の画像。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `title`

`Accordion` の見出し。押すと開閉します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `value`

`Badge` の件数か文字。省略すると点だけを出し、0 は出しません。`SearchBar` では今の文字です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| string` | なし | すべて |

`Card` に固有の props はありません。`SearchBar` には [Input の props](input.md) も使えます。
