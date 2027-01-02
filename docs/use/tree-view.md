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

## 出るときの動き

行は、表示されるときと枝を開いたときに、上から少し下りながら現れます。開いた行が最初から 100 を超える一覧は、表示されるときに全体が一度だけ動き、枝を開いたときの行の動きはありません。途中で 100 を超えた一覧も、その後は行が動きません。OS の「視差効果を減らす」が有効なときは動きません。

動きは CSS で変えられます。

```css
/* 動きをなくす */
.ruvo-tree > .ruvo-tree-row,
.ruvo-tree > .ruvo-virtual-list {
	animation: none;
}
```

## 閉じるときの動き

標準では、枝を閉じると中の行はすぐに消えます。アプリの CSS で `.ruvo-tree-row.ruvo-leaving` に動きを指定すると、中の行を残して動かし、終わってから取り除きます。名前、時間、遅延は自由に指定でき、`animation: none` で無効にできます。

```css
.ruvo-tree-row.ruvo-leaving {
	animation: tree-out 160ms ease-in 40ms forwards;
}

@keyframes tree-out {
	to {
		opacity: 0;
		transform: translateY(-6px);
	}
}
```

消えていく行は操作を受けず、支援技術にも伝えません。途中で開き直すと、行は戻ります。

開いた行が 100 を超えて [VirtualList](virtual-list.md) を使っているときは、閉じた時点で
作ってあった行 (画面内とその前後の数行) だけを残して動かします。スクロールして
表示範囲から外れた行の終了は待ちません。閉じると 100 行以下になる場合は、
動きが終わってから通常の一覧に戻します。

次の場合は、すぐに消えます。

- OS の「視差効果を減らす」が有効なとき
- 動きの終了を通知できない古いホスト

動きが終わらない指定(繰り返し続ける、一時停止など)は待ちません。終了の通知が届かないときは、約 10 秒で取り除きます。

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
