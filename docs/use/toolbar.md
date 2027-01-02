# Toolbar、ControlGroup、EmptyState

画面の上下の操作の並び、ボタンをまとめる枠、中身がないときの表示です。どの OS でも Ruvo が描きます。

```tsx
import { Button, ControlGroup, EmptyState, Toolbar } from "ruvo";

export default function App() {
	return (
		<Toolbar
			title="メモ"
			trailing={<Button title="追加" />}
			bottom={
				<ControlGroup aria-label="文字の操作">
					<Button title="コピー" />
					<Button title="貼り付け" />
				</ControlGroup>
			}
		>
			<EmptyState icon="📝" title="メモはありません" description="追加を押すと書けます。" />
		</Toolbar>
	);
}
```

`Toolbar` は親の高さを使い、上の帯と下の帯の間に子を置きます。切り欠きを避けるときは [SafeAreaView](safe-area-view.md) の中に置きます。`ControlGroup` をまとまりとして読み上げるには `aria-label` を付けます。[View の props](view.md) も使えます。

操作を一つのボタンにまとめるときは、`leading`、`trailing`、`bottom` に
[`MenuButton`](context-menu.md) を置けます。iOS でボタンから直接標準メニューを開くには、
`<MenuButton variant="bordered" items={items}>操作</MenuButton>` のように指定します。

## Props

### `leading`

`Toolbar` の上の左。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `title`

`Toolbar` の上の中央、または `EmptyState` の見出し。文字列は見出しとして読み上げます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `trailing`

`Toolbar` の上の右。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `bottom`

`Toolbar` の下の帯。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `vertical`

`ControlGroup` を縦に並べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `icon`

`EmptyState` の絵柄。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `description`

`EmptyState` の説明。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `actions`

`EmptyState` の下のボタンなど。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |
