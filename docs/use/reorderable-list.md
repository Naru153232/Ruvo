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

つまみを引くか、行を長押ししてから動かします。つまみにフォーカスすると上下の矢印で動かし、Delete キーで削除できます。支援技術の操作にも同じ項目が出ます。削除は [SwipeActions](swipe-actions.md) でもできます。引いている行が端に近づくと、外側の [ScrollView](scroll-view.md) を自動でスクロールします。`height` か、CSS の class や親の並びで高さが決まると、一覧の中でスクロールし、見えている行だけを作ります。行の大きさは行の中身の CSS で決まり、実測して使います。高さが決まらないときは、すべての行を作り、外側の入れ物でスクロールします。100 件を超えるか、指定の高さに収まらない一覧は [VirtualList](virtual-list.md) の構造になり、画面外の行の state は残りません。一覧に指定した `gap` は行の位置の計算に入らないので、間隔は行の中身の余白で作ります。[RefreshView](refresh.md) の中でも進みます。ほかの要素のスクロールは、自動では進めません。引いている間に項目が増減しても、引いた行を動かします。引いた行が消えるか `disabled` になると、動かさずに終えます。[View の props](view.md) も使えます。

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

行を見分ける値を返します。並べ替えても同じ項目に同じ値を返すように、項目の ID などを使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number) => Key` | なし | すべて |

### `onMove`

行を動かすと呼びます。`to` は動かした後の番号です。

この中で `moveItem` を使って `data` を更新すると、指を離した位置から新しい並びへ滑らかに移ります。
保存に時間がかかる場合は、画面の並びを先に更新します。次の描画で反映するアプリのため、
指を離してから約 150 ミリ秒は並びの変更を待ちます。変更がなければ元の位置へ戻ります。
「動きを減らす」が有効なときは、待ち時間や移動のアニメーションを省きます。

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

### `height`

一覧の高さ(px)。指定すると一覧の中でスクロールし、見えている行だけを作ります。省いて CSS の class や親で高さを決めても同じです。
親や CSS が高さを決め直したときは、枠線と余白を除いた実際の高さを使います。
行の間隔は [VirtualList](virtual-list.md) と同じく、各行の内側に余白を設けて調整します。
一覧全体に指定した `gap` は行の高さに含まれません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |
