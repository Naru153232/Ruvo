# ComboBox

候補を出しながら、好きな文字も入力できる欄です。

```tsx
import { ComboBox, state } from "ruvo";

const city = state("");

export default function App() {
	return (
		<ComboBox
			aria-label="都市"
			options={["Tokyo", "Toronto", "Osaka"]}
			value={city.value}
			onChange={(next) => (city.value = next)}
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

入力でも、候補を選んでも呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `options`

候補。入力した文字を含むものに絞ります。大文字と小文字は区別しません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly string[]` | なし | すべて |

### `placeholder`

空のときの案内。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `value`

欄の文字。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## 動き

- OS の部品があるホストではそれを重ね、なければ Ruvo が描きます。`native={false}` のときと、ほかの要素に隠れる間も Ruvo が描きます。CSS で見た目を作るときは `native={false}` を指定します。
- 上下の矢印で候補を移り、Enter で選び、Escape か戻る操作で閉じます。無効にしたときも閉じます。
