# TreeView

階層を開閉して選ぶ一覧です。どの OS でも Ruvo が描きます。

```tsx
import { TreeView, View, state } from "ruvo";

const selected = state("app");

export default function App() {
	return (
		<View padding={16}>
			<TreeView
				aria-label="ファイル"
				data={[{ id: "src", label: "src", children: [{ id: "app", label: "App.tsx" }] }]}
				defaultExpanded={["src"]}
				selected={selected.value}
				onSelect={(id) => (selected.value = id)}
			/>
		</View>
	);
}
```

山形を押すと開閉します。キーボードは上下の矢印と Home、End で移り、右の矢印で開き、左の矢印で閉じるか親へ移ります。開いた行が 100 を超えると [VirtualList](virtual-list.md) を使い、見えている行だけを作ります。支援技術には、`aria-label` のある一覧と、深さ、開閉、選択を持つ行として伝えます。同じ役割のない iOS ではボタンになり、深さは伝えません。Android も深さは伝えません。[View の props](view.md) も使えます。

## Props

### `data`

項目の並び。`{ id, label, icon?, children? }` で、`id` は木の中で重ならないようにします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly TreeNode[]` | なし | すべて |

### `expanded`

開いている項目の `id`。省略すると部品が持ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly string[]` | なし | すべて |

### `defaultExpanded`

部品が開閉を持つときの、最初に開く項目。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly string[]` | `[]` | すべて |

### `onExpandedChange`

開閉が変わると呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(expanded: string[]) => void` | なし | すべて |

### `selected`

選んでいる項目の `id`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `onSelect`

項目を押すと呼びます。省略すると、押すと開閉します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(id: string, node: TreeNode) => void` | なし | すべて |

### `height`

行が多いときの一覧の高さ(px)。省いたときは CSS の `.ruvo-tree > .ruvo-virtual-list { height: … }` でも変えられます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `400` | すべて |
