# SegmentedControl、Stepper、PageControl

短い候補から一つを選ぶ、数を増減する、今のページを示す部品です。値はアプリが持ちます。

```tsx
import { PageControl, SegmentedControl, Stepper, View, state } from "ruvo";

const range = state("week");
const count = state(1);
const page = state(0);

export default function App() {
	return (
		<View>
			<SegmentedControl
				options={[{ value: "week", label: "週" }, { value: "month", label: "月" }]}
				value={range.value}
				onChange={(next) => (range.value = next)}
			/>
			<Stepper value={count.value} min={0} max={9} onChange={(next) => (count.value = next)} />
			<PageControl count={3} index={page.value} onChange={(next) => (page.value = next)} />
		</View>
	);
}
```

[View の props](view.md) も使えます。

## Props

### `color`

`SegmentedControl` の選んでいる候補と、`PageControl` の今の点の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `count`

`PageControl` のページの数。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `index`

`PageControl` の今のページ。0 から数えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `max`

`Stepper` の最大値。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `min`

`Stepper` の最小値。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `native`

`false` で、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onChange`

次の値かページを受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(next) => void` | なし | すべて |

### `options`

`SegmentedControl` の候補。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(string \| { value: string; label: string })[]` | なし | すべて |

### `step`

`Stepper` で一度に増減する量。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `trackColor`

`PageControl` のほかの点の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `value`

`SegmentedControl` は今の候補の値、`Stepper` は今の数。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| number` | なし | すべて |

## OS の部品

| 部品 | iOS | macOS | Android | Windows | Linux、Web |
|---|---|---|---|---|---|
| `SegmentedControl` | `UISegmentedControl` | `NSSegmentedControl` | Ruvo が描く | Ruvo が描く | Ruvo が描く |
| `Stepper` | `UIStepper` | `NSStepper` | Ruvo が描く | `msctls_updown32` | Ruvo が描く |
| `PageControl` | `UIPageControl` | Ruvo が描く | Ruvo が描く | Ruvo が描く | Ruvo が描く |

色を指定して OS の部品がその色に対応しないときと、`native={false}` のときは、Ruvo が描きます。実機では未確認です。
