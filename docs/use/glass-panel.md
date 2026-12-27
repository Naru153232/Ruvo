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
| `interactive` | 触れている間にガラスを反応させる。省略すると `false`。Ruvo 0.1.21 以降 |
| `onTap` | 押したとき |

大きさは `style` か CSS で指定します。指定がなければ高さは 96px 以上です。

## OS ごとの表示

- iOS は OS の部品になります。`ruvo dev ios` でも同じです。iOS 26 以降は Liquid Glass で、`interactive` を付けると触れている間に反応します。それより前は通常のぼかしです。
- macOS も OS の部品になります。`ruvo dev macos` でも同じです。macOS 26 以降は Liquid Glass、それより前は通常のぼかしです。
- 他の OS は [GlassView](glass-view.md) で描きます。
- 子の部品は置けません。中に部品を置くときは `GlassView` を使います。
- macOS の Liquid Glass には OS の反応の指定がないので、macOS では `interactive` は効きません。
