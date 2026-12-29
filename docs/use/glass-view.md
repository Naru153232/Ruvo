# GlassView

後ろに描いたものをぼかす、半透明の面です。子には Ruvo の部品をそのまま置けます。SwiftUI の `glassEffect` にあたります。

| 部品 | 役割 |
|---|---|
| `GlassView` | ガラスの面だけ。中身と余白は自分で決めます。 |
| [GlassPanel](glass-panel.md) | 非推奨。次の版で削除します。 |
| [GlassContainer](glass-container.md) | 近いガラスをつなげるまとまり。自分では何も描きません。 |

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

- 角の丸みや影は `style` や CSS の `.ruvo-glass` で変えられます。
- ガラスの後ろに何かを描くと効果が見えます。`Stack` で背景の画像の上に重ねるなどします。

## GlassView に見出しを置く

見出しのある板は、`GlassView` の中に `Text` を置いて作ります。押せる板にするときは `onPress` と `role="button"` を指定します。

```tsx
import { GlassView, Text } from "ruvo";

export default function App() {
	return (
		<GlassView
			padding={20}
			style={{ borderRadius: 24 }}
			tint="rgba(0, 122, 255, 0.35)"
			interactive
			role="button"
			onPress={() => console.log("tap")}
		>
			<Text style={{ fontSize: 20, fontWeight: 700 }}>ガラスの板</Text>
			<Text>押すと反応します</Text>
		</GlassView>
	);
}
```

## Props

### `variant`

`clear` は背景がより透けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"regular" \| "clear"` | `"regular"` | すべて |

### `tint`

ガラスに付ける色。透ける色 (`rgba(0, 122, 255, 0.25)` など) を指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `interactive`

触れている間にガラスが反応します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

近い `GlassView` をつなげるには [GlassContainer](glass-container.md) を使います。

## iOS と macOS の Liquid Glass

iOS 26 と macOS 26 以降では、`GlassView` は OS のガラス (`UIGlassEffect`、`NSGlassEffectView`) になります。子はこれまでどおり Ruvo が描き、ガラスの上に重ねます。`variant` はガラスの種類、`tint` は色に使います。影、背景、枠線の指定は使わず、OS のガラスの見た目になります。角の丸みは `border-radius` に従います。`interactive` は SwiftUI の `.interactive()` と同じ OS の反応になります。

- ガラスの中身と、それに重ねて後から描く要素 (Modal、下タブなど) は、ガラスより手前の面に描きます。重ならない要素は下の面に残るので、後のガラスもその背景をぼかせます。
- ガラスを入れ子にした場合、内側は Ruvo がぼかして描きます。
- ほかのガラスや、その手前に描いたものに重なるガラスは、Ruvo がぼかして描きます。同じ `GlassContainer` の中のガラスは、重ねても OS のガラスのままつながります。
- ガラスがある画面は面をもう一枚描くので、メモリと描画の負担が増えます。

## 制限

- iOS 26 と macOS 26 より前、他の OS は、CSS の `backdrop-filter` で Ruvo がぼかして描きます。
- `interactive` は、iOS 以外では触れている間に少し大きくします。iOS 26 より前は反応しません。
- 後ろを描き直してぼかすので、大きな面やスクロールする画面で多く使うと重くなります。
- ぼかして描く場合は、後ろの OS の部品 (動画、ネイティブの部品) をぼかせません。
