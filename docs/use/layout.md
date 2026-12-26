# レイアウト部品

`View` にクラスを付けた部品です。`View` と同じ属性を指定でき、見た目の既定値はアプリの CSS で上書きできます。

```tsx
import { Container, Divider, Row, Spacer, Text } from "ruvo";

<Container padding={16} gap={12}>
	<Row gap={8}>
		<Text>見出し</Text>
		<Spacer />
		<Text>右端</Text>
	</Row>
	<Divider />
</Container>;
```

| 名前 | 使い方 |
|---|---|
| `Row` / `Column` | 子を横、縦に並べる。CSS で `display: flex` を指定し直すと、向きも指定が必要になる |
| `Container` | 中身の幅を 960px までにして中央に置く |
| `Grid` | 子を格子に並べる。`columns={3}` で同じ幅の3列。文字列なら `grid-template-columns` の値になる |
| `List` | `data`(`items`)を `renderItem` で並べる。`ListHeaderComponent`、`ListFooterComponent`、`ListEmptyComponent`、`ItemSeparatorComponent`、`numColumns` も使える。件数が多いときは [VirtualList](virtual-list.md) か [SectionList](section-list.md) を使う |
| `Stack` | 子を同じ場所に重ねる。大きさは CSS か親で指定する |
| `Spacer` | 並びの残りの空間を埋める |
| `Divider` | 区切りの線。`Row` の直下では縦線になる |

`* { margin: 0 }` のような一括指定は、`Container` の中央寄せも上書きします。

[SafeAreaView](safe-area-view.md) ・ [ScrollView](scroll-view.md)

## 部品ごとの props

ここに挙げた props の対応 OS は、iOS、Android、macOS、Windows、Linux、Web です。[View の props](view-text-button.md) も使えます。`style` に同じ指定を書くと `style` が勝ちます。

| 部品 | props |
|---|---|
| `Row` / `Column` | `align`(`start` `center` `end` `stretch` `baseline`)、`justify`(`start` `center` `end` `between` `around` `evenly`)、`wrap`、`reverse` |
| `Grid` | `columns`、`rows`(数か CSS の値)、`columnGap`、`rowGap`(px) |
| `Container` | `maxWidth`(省略時 960px) |
| `Spacer` | `size`(px)。指定すると、その長さだけ空ける |
| `Divider` | `thickness`、`inset`(px)、`color`、`orientation`(`horizontal` `vertical`) |
