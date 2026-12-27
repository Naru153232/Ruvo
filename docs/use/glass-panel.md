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
| `onTap` | 押したとき |

大きさは `style` か CSS で指定します。指定がなければ高さは 96px 以上です。

## OS ごとの表示

- `ruvo build ios` の配布版は OS の部品になります。iOS 26 以降は、触れると反応する Liquid Glass で、それより前は通常のぼかしです。
- `ruvo build macos` の配布版も OS の部品になります。macOS 26 以降は Liquid Glass、それより前は通常のぼかしです。
- `ruvo dev` と他の OS は [GlassView](glass-view.md) で描きます。iOS 26 以降の見た目は Liquid Glass ですが、触れたときの反応はありません。
- 子の部品は置けません。中に部品を置くときは `GlassView` を使います。
- iOS と macOS の板の見た目と押した反応は、画面で確認していません。
