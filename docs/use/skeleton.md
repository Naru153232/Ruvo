# 読み込み中の形(Skeleton)

内容が出る前に、同じ形の面を点滅させて示します。

```tsx
import { Skeleton, Suspense, Text, View, createResource } from "velix";

const article = createResource(async () => "本文");

function Body() {
	return <Text>{article.read()}</Text>;
}

export default function App() {
	return (
		<View aria-label="記事">
			<Suspense fallback={<Skeleton lines={3} />}>
				<Body />
			</Suspense>
			<Skeleton width={48} height={48} radius={24} />
		</View>
	);
}
```

| 属性 | 意味 |
|---|---|
| `width` `height` | 大きさ。数値は px。高さの省略時は 16 |
| `radius` | 角の丸み。丸は大きさの半分 |
| `lines` | 文字の行のように並べる本数。最後は短くする |

`class` と `style` で色を変えられます。読み上げの対象外なので、読み込み中と伝える必要がある場面では `Spinner` に `aria-label` を付けます。
