# ReorderableList

並べ替えと削除のできる一覧です。並びはアプリが持ちます。どの OS でも Ruvo が描きます。

```tsx
import { ReorderableList, Text, View, moveItem, state } from "ruvo";

const tasks = state(["散歩", "読書", "買い物"]);

export default function App() {
	return (
		<View padding={16}>
			<ReorderableList
				data={tasks.value}
				keyExtractor={(task) => task}
				itemLabel={(task) => task}
				renderItem={(task) => <Text>{task}</Text>}
				onMove={(from, to) => (tasks.value = moveItem(tasks.value, from, to))}
				onDelete={(index) => (tasks.value = tasks.value.filter((_, at) => at !== index))}
			/>
		</View>
	);
}
```

つまみを引くか、行を長押ししてから動かします。つまみにフォーカスすると上下の矢印で動かし、Delete キーで削除できます。支援技術の操作にも同じ項目が出ます。削除は [SwipeActions](swipe-actions.md) でもできます。すべての行を作り、引いている間は一覧を自動でスクロールしないので、長い一覧には向きません。[View の props](view.md) も使えます。

## Props

### `data`

行の値の並び。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly T[]` | なし | すべて |

### `renderItem`

1 行の中身を作ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number) => Child` | なし | すべて |

### `keyExtractor`

行を見分ける値を返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number) => Key` | なし | すべて |

### `onMove`

行を動かすと呼びます。`to` は動かした後の番号です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(from: number, to: number) => void` | なし | すべて |

### `onDelete`

指定すると削除できます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(index: number) => void` | なし | すべて |

### `itemLabel`

つまみの読み上げに足す行の名前。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number) => string` | なし | すべて |

### `ListEmptyComponent`

件数が 0 のときの表示。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |
