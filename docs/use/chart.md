# Chart

棒、折れ線、面、点、円のグラフです。どの OS でも Ruvo が [Canvas](canvas.md) に描きます。

```tsx
import { Chart, View } from "ruvo";

export default function App() {
	return (
		<View padding={16} gap={24}>
			<Chart
				type="bar"
				aria-label="月ごとの気温"
				labels={["1月", "2月", "3月"]}
				series={[{ name: "東京", values: [6, 7, 11] }, { name: "札幌", values: [-3, -2, 2] }]}
			/>
			<Chart type="pie" labels={["食費", "住居"]} series={[{ name: "支出", values: [40, 60] }]} />
		</View>
	);
}
```

触れるか、マウスを重ねるか、左右の矢印で値を選ぶと、上に文字で出します。読み上げには系列と値の説明を付けます。系列の色は `.ruvo-chart-c1` から `.ruvo-chart-c8` の `color` で変えられ、9 個目からは繰り返します。横軸の名前が重なるときは間引きます。データがないときは、その旨を文字で出します。[View の props](view.md) も使えます。

## Props

### `type`

グラフの種類。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"bar" \| "line" \| "area" \| "point" \| "pie"` | なし | すべて |

### `labels`

横軸の名前。円グラフでは扇形の名前です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly string[]` | なし | すべて |

### `series`

系列。`{ name, values, color? }` で、`null` は値なしです。円グラフは最初の系列の 0 より大きい値を描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly ChartSeries[]` | なし | すべて |

### `height`

描く部分の高さ(px)。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `220` | すべて |

### `legend`

凡例を出すか。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | 系列が 2 つ以上と円グラフで `true` | すべて |

### `formatValue`

軸と値の書き方。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: number) => string` | なし | すべて |

### `onSelect`

値を選ぶと番号を、外すと `null` を渡します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(index: number \| null) => void` | なし | すべて |
