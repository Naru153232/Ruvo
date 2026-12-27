# ColorPicker

色を選びます。丸い色見本を押すと開きます。

```tsx
import { ColorPicker, state } from "ruvo";

const color = state("#007aff");

export default function App() {
	return <ColorPicker aria-label="線の色" value={color.value} onChange={(next) => (color.value = next)} />;
}
```

[View の props](view.md) も使えます。

## Props

### `alpha`

透明度も選びます。`onChange` は `#rrggbbaa` を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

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

色が変わると呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `value`

`#rrggbb` か `#rrggbbaa`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## 動き

- OS の色の部品、OS の色の画面、Ruvo の面の順に、使えるものを開きます。
- Ruvo の面には、色相、彩度、明度 (`alpha` なら不透明度も) のスライダー、色の見本、`#` の入力欄があります。
- アプリが `value` を変えなければ、操作を終えた後にスライダーは今の色の位置へ戻ります。
- 開いている間に無効にすると閉じます。
