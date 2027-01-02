# WheelPicker

縦に回して 1 つを選びます。

```tsx
import { WheelPicker, state } from "ruvo";

const fruit = state("みかん");

export default function App() {
	return (
		<WheelPicker
			aria-label="果物"
			options={["りんご", "みかん", "ぶどう"]}
			value={fruit.value}
			onChange={(next) => (fruit.value = next)}
		/>
	);
}
```

[View の props](view.md) も使えます。

## Props

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `native`

`false` にすると、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onChange`

選んだ行が変わると呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `options`

候補。文字だけなら、それが値にもなります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly (string \| { value: string; label: string })[]` | なし | すべて |

### `value`

選んでいる値。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## 動き

- OS の部品があるホストではそれを重ね、なければ Ruvo が描きます。`native={false}` のときと、ほかの要素に隠れる間も Ruvo が描きます。CSS で見た目を作るときは `native={false}` を指定します。
- 親のスクロールバーが輪の前を通っても、OS の部品を維持します。アプリの別の要素が重なるときは従来どおり Ruvo が描きます。
- Ruvo の描画は、スクロールが止まった行を選びます。行を押しても選べます。停止を待つ間に OS の輪やアプリで別の行を選ぶと、新しい選択が優先されます。
- フォーカスして、上下の矢印で 1 つずつ、PageUp と PageDown で 5 つずつ、Home と End で端へ移ります。
