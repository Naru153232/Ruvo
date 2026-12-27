# GlassPanel

見出しと説明を持つ、Liquid Glass の板です。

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

| 属性 | 意味 |
|---|---|
| `title`、`subtitle` | 見出しと説明 |
| `clear` | 背景がより透けるガラス |
| `tint` | 色。`#rrggbb` で指定する |
| `radius` | 角の丸み。省略すると 24 |
| `interactive` | 触れている間にガラスを反応させる。省略すると `false` |
| `onTap` | 押したとき |

大きさは `style` か CSS で指定します。指定がなければ高さは 96px 以上です。

## OS ごとの表示

`GlassPanel` は [GlassView](glass-view.md) に見出しと説明を足した部品です。見た目と `interactive` の反応は `GlassView` と同じで、子も置けます。
