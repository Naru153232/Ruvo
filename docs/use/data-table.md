# DataTable

列と行の表です (SwiftUI の Table)。`ruvo` の型 `Table` と重ならないように `DataTable` という名前です。どの OS でも Ruvo が描きます。

```tsx
import { DataTable, View, state } from "ruvo";

const selected = state<(string | number)[]>([]);
const fruits = [
	{ id: "apple", name: "りんご", price: 180 },
	{ id: "orange", name: "みかん", price: 90 },
];

export default function App() {
	return (
		<View padding={16}>
			<DataTable
				aria-label="果物"
				columns={[
					{ key: "name", title: "名前", sortable: true },
					{ key: "price", title: "値段", width: 100, align: "end", sortable: true },
				]}
				data={fruits}
				keyExtractor={(row) => row.id}
				defaultSort={{ key: "price", direction: "ascending" }}
				selected={selected.value}
				onSelectionChange={(next) => (selected.value = next)}
			/>
		</View>
	);
}
```

幅が足りないときは横にスクロールします。行が 100 を超えると [VirtualList](virtual-list.md) を使い、見えている行だけを作ります。行を選べる表は、上下の矢印と Home、End で行を移れます。`render` を使う列がある表では、行を選ぶ操作を行の中の別のボタンとして伝え、`render` の中身はそのまま読み上げて操作できます。このボタンの名前は `render` を使わない列の値です。[View の props](view.md) も使えます。

## Props

### `columns`

列。`{ key, title, width?, align?, sortable?, compare?, render? }`。`width` がない列は残りの幅を分けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly TableColumn[]` | なし | すべて |

### `data`

行の値の並び。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly T[]` | なし | すべて |

### `keyExtractor`

行を見分ける値を返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(row: T, index: number) => Key` | なし | すべて |

### `sort`

並べ替えの状態。省略すると部品が持ちます。`null` は並べ替えません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ key, direction } \| null` | なし | すべて |

### `defaultSort`

部品が並べ替えを持つときの、最初の状態。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ key, direction }` | なし | すべて |

### `onSortChange`

並べ替えできる見出しを押すと呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(sort: TableSort) => void` | なし | すべて |

### `manualSort`

`data` を並べ替え済みで渡すときに指定し、部品では並べ替えません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `selected`

選んでいる行の key。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly Key[]` | `[]` | すべて |

### `onSelectionChange`

指定すると行を選べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(selected: Key[]) => void` | なし | すべて |

### `selectionMode`

`multiple` は、押すたびに選ぶと外すを切り替えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"single" \| "multiple"` | `"single"` | すべて |

### `height`

行が多いとき(100 行を超えるとき)の、行を出す部分の高さ(px)。省いたときは CSS の `.ruvo-table-content > .ruvo-virtual-list { height: … }` でも変えられます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `400` | すべて |
