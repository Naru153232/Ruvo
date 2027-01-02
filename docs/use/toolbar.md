# Toolbar、ControlGroup、EmptyState

画面の上下の操作の並び、ボタンをまとめる枠、中身がないときの表示です。iOS の `Toolbar` の帯は OS の標準の部品、ほかは Ruvo が描きます。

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

## iOS の標準の帯

iOS では、上の帯は `UINavigationBar`、下の帯は `UIToolbar` になります。iOS 26 以降は Liquid Glass です。書き方はほかの OS と同じです。

帯ごとに、中身が次のものだけのときに OS の部品にします。

- `Button`、[SystemButton](system-button.md)、[MenuButton](context-menu.md)
- 上のボタンをまとめる `ControlGroup` (横向き) と `<>...</>`
- ボタンの中の文字と [SymbolView](symbol-view.md)。絵柄だけのボタンには `aria-label` を付けます
- 上の帯の `title` は文字列

ほかの部品を置いたり、`style`、`class` などボタンの見た目の指定を付けたりした帯は、Ruvo が描きます。色は `Button` の `color` と `SymbolView` の `color` を `#rrggbb` で指定します。`MenuButton` に `onOpen` か `onClose` を付けた帯も Ruvo が描きます。

帯の見た目をアプリの CSS で変えたいときは `native={false}` にします。`classNames` か `styles` を指定した場合も Ruvo が描きます。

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

### `native`

`false` にすると、iOS でも `Toolbar` の帯を Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | iOS |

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
