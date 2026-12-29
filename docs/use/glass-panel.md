# GlassPanel

見出しと説明を持つ、Liquid Glass の板です。

> **非推奨:** `GlassPanel` は次の版で削除します。使うと警告を出しますが、動きは変わりません。代わりに [GlassView](glass-view.md) を使ってください。書き方は [GlassView に見出しを置く](glass-view.md#glassview-に見出しを置く) にあります。

ガラスそのものは [GlassView](glass-view.md) です。`GlassPanel` は、見出しと説明、高さと余白の既定値、押したときのボタンとしての扱いを足しただけの部品です。自分で中身を組むときは `GlassView` を使います。

```tsx
import { GlassPanel } from "ruvo";

export default function App() {
	return (
		<GlassPanel
			title="ガラスの板"
			subtitle="押すと反応します"
			tint="#007aff"
			radius={24}
			interactive
			onTap={() => console.log("tap")}
		/>
	);
}
```

大きさは `style` か CSS で指定します。指定がなければ高さは 96px 以上です。

## Props

### `title`、`subtitle`

見出しと説明。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `clear`

背景がより透けるガラス。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `tint`

色。`#rrggbb` で指定する。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `radius`

角の丸み。省略すると 24。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `24` | すべて |

### `interactive`

触れている間にガラスを反応させる。省略すると `false`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `onTap`

押したとき。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

## OS ごとの表示

`GlassPanel` は [GlassView](glass-view.md) に見出しと説明を足した部品です。見た目と `interactive` の反応は `GlassView` と同じで、子も置けます。
