# Rating

星の数で評価を示し、選びます。

```tsx
import { Rating, state } from "ruvo";

const stars = state(3);

export default function App() {
	return <Rating value={stars.value} onChange={(next) => (stars.value = next)} />;
}
```

[View の props](view.md) も使えます。

## Props

### `allowHalf`

半分の星を表示して選べるようにします。指定すると Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `color`

塗る色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | `#f59e0b` | すべて |

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `max`

星の総数。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `5` | すべて |

### `native`

`false` にすると、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onChange`

選ぶと呼びます。省略すると表示だけになります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: number) => void` | なし | すべて |

### `value`

星の数。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

## 動き

- OS の部品があるホストではそれを重ね、なければ Ruvo が描きます。`native={false}` のときと、ほかの要素に隠れる間も Ruvo が描きます。CSS で見た目を作るときは `native={false}` を指定します。
- 表示だけのときは Ruvo が描きます。
- フォーカスして、矢印キーで変え、Home と End で端へ移ります。
