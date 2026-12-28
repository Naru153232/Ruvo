# Gauge

量が範囲のどこにあるかを、棒か弧で示します。割合を示す円は [Progress](progress.md) の `variant="circular"` を使います。

```tsx
import { Gauge } from "ruvo";

export default function App() {
	return <Gauge label="残量" value={70} min={0} max={100} currentValueLabel="70%" />;
}
```

[View の props](view.md) も使えます。

## Props

### `color`

塗る色。配列は段階の色で、範囲を等分して、値がある段の色で塗ります。配列のときは Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| string[]` | `#2563eb` | すべて |

### `currentValueLabel`

今の値を表す文字。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `label`

何の量かを示す文字。読み上げにも使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `max`

範囲の終わり。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `min`

範囲の始まり。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | すべて |

### `native`

`false` にすると、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `value`

今の値。範囲に収めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `variant`

`circular` は弧で示します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"linear" \| "circular"` | `"linear"` | すべて |

## 動き

- OS の部品があるホストではそれを重ね、なければ Ruvo が描きます。`native={false}` のときと、ほかの要素に隠れる間も Ruvo が描きます。CSS で見た目を作るときは `native={false}` を指定します。
- OS の部品で円の形を見せるときは、`currentValueLabel` を円の下に出します。
