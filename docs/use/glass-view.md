# GlassView

後ろに描いたものをぼかす、半透明の面です。子には Ruvo の部品をそのまま置けます。

```tsx
import { GlassView, Text } from "ruvo";

export default function App() {
	return (
		<GlassView padding={16} variant="regular" tint="rgba(0, 122, 255, 0.25)">
			<Text>ガラスの上の文字</Text>
		</GlassView>
	);
}
```

- `variant="clear"` は背景がより透けます。
- `tint` に透ける色 (`rgba(0, 122, 255, 0.25)` など) を指定すると、色が付きます。
- `interactive` を付けると、触れている間にガラスが反応します。省略すると反応しません。Ruvo 0.1.21 以降で使えます。
- 角の丸みや影は `style` や CSS の `.ruvo-glass` で変えられます。
- ガラスの後ろに何かを描くと効果が見えます。`Stack` で背景の画像の上に重ねるなどします。

## GlassContainer でつなげる

`GlassContainer` の中の `GlassView` は、`spacing` より近づくとガラスがつながります。動かすと、離れたりくっついたりします。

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

Ruvo 0.1.22 以降で使えます。つながるのは iOS 26 と macOS 26 以降です。ほかの環境では別々のガラスのまま表示します。重ねて置いたガラスは Ruvo が描くので、つながりません。

## iOS と macOS の Liquid Glass

iOS 26 と macOS 26 以降では、`GlassView` は OS のガラス (`UIGlassEffect`、`NSGlassEffectView`) になります。子はこれまでどおり Ruvo が描き、ガラスの上に重ねます。`variant` はガラスの種類、`tint` は色に使います。影、背景、枠線の指定は使わず、OS のガラスの見た目になります。角の丸みは `border-radius` に従います。`interactive` は SwiftUI の `.interactive()` と同じ OS の反応になります。

- ガラスの中身と、それに重ねて後から描く要素 (Modal、下タブなど) は、ガラスより手前の面に描きます。重ならない要素は下の面に残るので、後のガラスもその背景をぼかせます。
- ガラスを入れ子にした場合、内側は Ruvo がぼかして描きます。
- ほかのガラスや、その手前に描いたものに重なるガラスは、Ruvo がぼかして描きます。
- ガラスがある画面は面をもう一枚描くので、メモリと描画の負担が増えます。

## 制限

- iOS 26 と macOS 26 より前、他の OS は、CSS の `backdrop-filter` で Ruvo がぼかして描きます。
- `interactive` は、iOS 以外では触れている間に少し大きくします。iOS 26 より前は反応しません。
- 後ろを描き直してぼかすので、大きな面やスクロールする画面で多く使うと重くなります。
- ぼかして描く場合は、後ろの OS の部品 (動画、ネイティブの部品) をぼかせません。
