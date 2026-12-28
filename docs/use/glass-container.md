# GlassContainer

中の [GlassView](glass-view.md) を一まとまりにして、`spacing` より近いガラスを 1 つの形につなげます。動かすと、離れたりくっついたりします。[GlassPanel](glass-panel.md) もつながります。

SwiftUI の `GlassEffectContainer` にあたる部品です。

```tsx
import { GlassContainer, GlassView, Text } from "ruvo";

export default function App() {
	return (
		<GlassContainer spacing={24} style={{ flexDirection: "row", gap: 8, padding: 16 }}>
			<GlassView padding={16} interactive>
				<Text>戻る</Text>
			</GlassView>
			<GlassView padding={16} interactive>
				<Text>進む</Text>
			</GlassView>
		</GlassContainer>
	);
}
```

## Props

### `spacing`

この距離(px)より近いガラスがつながります。並びの `gap` より大きくすると、止まっていてもつながります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `16` | すべて |

## OS ごとの表示

- iOS 26 と macOS 26 以降は、OS の Liquid Glass がつなげます。つながり方は OS が決めます。
- ほかの環境は Ruvo が描きます。向かい合う面がなめらかにつながり、重ねたガラスは 1 つの形になります。色の違うガラスをつなげると、色がなだらかに変わります。
