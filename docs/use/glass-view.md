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
- 角の丸みや影は `style` や CSS の `.ruvo-glass` で変えられます。
- ガラスの後ろに何かを描くと効果が見えます。`Stack` で背景の画像の上に重ねるなどします。

## 制限

- CSS の `backdrop-filter` で Ruvo が描きます。iOS の Liquid Glass (`UIGlassEffect`) そのものではありません。OS の部品は描画面の上に重なるため、子に Ruvo の部品を置ける形にできないためです。タブバーは [NativeBottomTabs](bottom-tabs.md) で OS の見た目にできます。
- 後ろを描き直してぼかすので、大きな面やスクロールする画面で多く使うと重くなります。
- 後ろの OS の部品 (動画、ネイティブの部品) はぼかせません。
- テスト・ビルド・画面での確認は行っていません。
