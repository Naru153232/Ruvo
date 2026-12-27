# GlassContainer

中の [GlassView](glass-view.md) を一まとまりにして、`spacing` より近いガラスをつなげます。動かすと、離れたりくっついたりします。Ruvo 0.1.22 以降で使えます。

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

この距離(px)より近いガラスがつながります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `16` | iOS、macOS |

## OS ごとの表示

つながるのは iOS 26 と macOS 26 以降です。ほかの環境では別々のガラスのまま表示します。重ねて置いたガラスは Ruvo が描くので、つながりません。
