# ref（要素の操作）

表示中の要素にフォーカスを移したり、スクロールしたりします。

```tsx
import { Button, Input, ScrollView, Text, useRef, View } from "ruvo";
import type { ElementHandle } from "ruvo";

export default function App() {
	const name = useRef<ElementHandle | null>(null);
	const list = useRef<ElementHandle | null>(null);

	return (
		<View>
			<Input ref={name} aria-label="名前" />
			<ScrollView ref={list}>
				<Text>...</Text>
			</ScrollView>
			<Button onPress={() => name.current?.focus()}>入力する</Button>
			<Button onPress={() => list.current?.scrollToEnd()}>末尾へ</Button>
		</View>
	);
}
```

| 操作 | 内容 |
|---|---|
| `focus()` | フォーカスを移す。押せる要素と入力欄だけが受け取る |
| `blur()` | この要素にフォーカスがあれば外す |
| `measure(callback)` | 親の左上からの `x`、`y`、`width`、`height` と、画面の左上からの `pageX`、`pageY` を調べる |
| `measureInWindow(callback)` | 画面の左上からの `x`、`y`、`width`、`height` を調べる |
| `measureLayout(relativeTo, callback)` | ほかの要素の左上からの `x`、`y`、`width`、`height` を調べる。`relativeTo` には相手の `ref.current` を渡す |
| `scrollTo({ x, y })` | `ScrollView` などの位置を px で指定する。`column-reverse` や `rtl` で逆向きに並べた要素では、始まりが 0 で、上と左は負の値 |
| `scrollToEnd()` | 下端と右端まで動かす |

- `ref` は `useRef` の値か、要素を受け取る関数です。要素が消えたり参照を付け替えたりすると、前の参照には `null` を渡します。
- 計測の結果が届く前に参照が外れると、コールバックを呼びません。`measureLayout` では基準の要素の参照が外れた場合も同じです。
- 操作は次の描画の後に行うので、state を増やした直後の `scrollToEnd()` は増えた分まで動きます。
- `focus()` でキーボードが開くかは OS によります。Web では押下の処理の外から呼ぶと開かないことがあります。
- `VirtualList` は表示した行の大きさが確定するまで、末尾の位置がずれることがあります。
