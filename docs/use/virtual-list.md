# VirtualList

長い一覧を表示します。見えている行と前後の数行だけを作ります。[ScrollView](scroll-view.md) のスクロールの props と [View の props](view.md) を使えます。

```tsx
import { Text, VirtualList } from "ruvo";

export default function App() {
	const items = Array.from({ length: 10000 }, (_, i) => `項目 ${i + 1}`);

	return <VirtualList data={items} itemSize={44} height={400} renderItem={(item) => <Text>{item}</Text>} />;
}
```

`itemSize` を省くと、行は中身の大きさになります。表示した行から順に大きさが確定し、それより前の行の大きさが分かっても、見えている位置は動きません。

## 高さと行の大きさを CSS で決める

`height` と `itemSize` を省いても仮想化します。一覧の高さは CSS の class や親の並びで、行の大きさは行の中身の CSS で決められます。どちらも配置した結果を実測して使います。

```tsx
<VirtualList class="feed" data={items} renderItem={(item) => <Text class="feed-row">{item}</Text>} />
```

```css
.feed { height: 60vh; }
.feed-row { min-height: 56px; padding: 8px 16px; }
```

- `flex: 1` や `max-height` でも同じです。画面の回転などで高さが変わると、作る行も変わります。
- 高さを決める指定がなく中身に合わせて伸びる一覧(`ScrollView` の中など)は、実測を使わず、画面の大きさの分の行だけを作ります。外側のスクロールに合わせた行の入れ替えはしないので、この一覧には高さを指定します。
- `horizontal` では幅について同じように働きます。

`ListPart` は要素か、要素を作るコンポーネントです。

## Props

### `columnWrapperStyle`

`numColumns` が 2 以上のときの、行の指定です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Style` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `data / items`

一覧の値です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly T[]` | `[]` | iOS、Android、macOS、Windows、Linux、Web |

### `endReachedThreshold`

末尾までの残りの行の数で、`onEndReached` を早めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | iOS、Android、macOS、Windows、Linux、Web |

### `estimatedItemSize`

大きさが違う行の、表示する前の見積もり(px)です。行がこれより大幅に大きいか小さいときは、近い値を指定すると、まだ表示していない位置への移動が正確になります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `44` | iOS、Android、macOS、Windows、Linux、Web |

### `height / width`

一覧の大きさ(px)です。省くと CSS の class や親の並びで決まった大きさを実測して使います。CSS で別の大きさが決まったときも、実際の大きさに合わせて行を作ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `horizontal`

横に並べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS、Windows、Linux、Web |

### `initialScrollIndex`

最初に見せる値の番号です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | iOS、Android、macOS、Windows、Linux、Web |

### `inverted`

下(横向きは右)を始まりにして逆向きに並べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS、Windows、Linux、Web |

### `ItemSeparatorComponent`

行と行の間に置きます。コンポーネントには直前の値が `leadingItem` で渡ります。`itemSize` を指定したときは、区切りも含めた大きさにします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ListPart` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `itemLayoutDuration`

`data` または `items` を差し替えたとき、同じキーで残った行が移動する時間をミリ秒で指定します。例えば、行を削除した後に残りの行を 240 ms で詰めるには、項目ごとに変わらないキーを渡します。

```tsx
<VirtualList
	data={items}
	keyExtractor={item => item.id}
	itemLayoutDuration={240}
	renderItem={item => <Text>{item.title}</Text>}
/>
```

`keyExtractor` または `keyOf` を指定した 1 列の一覧で、更新の前後に作られていて番号と表示位置が変わった行が対象です。縦・横のどちらも、固定サイズと実測サイズを使えます。新しく作る行、固定見出し、スクロールだけの更新やサイズの再計測では動きを始めません。端末で動きを減らす設定が有効なときや、時間が 0 以下のときも動かしません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | iOS、Android、macOS、Windows、Linux、Web |

### `itemSize`

全行で同じ大きさ(px)です。はみ出す中身は切り取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `keyExtractor / keyOf`

行を見分ける値です。並べ替えや先頭への追加がある一覧では指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number) => Key` | 位置 | iOS、Android、macOS、Windows、Linux、Web |

### `ListEmptyComponent / empty`

件数が 0 のときに表示します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ListPart` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `ListFooterComponent`

末尾に置きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ListPart` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `ListHeaderComponent`

先頭に置きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ListPart` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `numColumns`

1 行に並べる件数です。横向きでは使えません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | iOS、Android、macOS、Windows、Linux、Web |

### `onEndReached`

末尾が近づいたら呼びます。件数が変わるまで二度は呼びません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `onEndReachedThreshold`

残りを、見える範囲の長さの倍数で指定します。`endReachedThreshold` より勝ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `onRefresh / refreshing`

引いて更新します。`refreshing` の間は先頭に進行中の表示を出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` / `boolean` | なし | iOS、Android、macOS |

### `onStartReached / onStartReachedThreshold`

始まりが近づいたら呼びます。距離は見える範囲の長さの倍数です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` / `number` | なし / `0` | iOS、Android、macOS、Windows、Linux、Web |

### `onViewableItemsChanged`

見えている項目のキーや位置が変わったときに呼びます。同じ位置で項目を入れ替える一覧では、`keyExtractor` または `keyOf` で項目ごとに違うキーを返します。`changed` には、見え始めた項目、見えなくなった項目、一覧内の位置が変わった項目が入ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `({ viewableItems, changed }) => void` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `overscan`

見える範囲の前後に余分に作る行の数です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `4` | iOS、Android、macOS、Windows、Linux、Web |

### `renderItem`

1 件分を作ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number) => Child` | 必須 | iOS、Android、macOS、Windows、Linux、Web |

### `stickyHeaderIndices`

この番号の値の行を、次の見出しに重ねられるまで端に残します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number[]` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `viewabilityConfig`

行のこの割合が見えたら、見えているとみなします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ itemVisiblePercentThreshold?: number }` | `0` | iOS、Android、macOS、Windows、Linux、Web |

## ref の操作

`ref` には [View の操作](view.md) に加えて次の操作があります。

### `scrollToIndex({ index, animated, viewPosition, viewOffset })`

番号の行へ移ります。`viewPosition` は 0 が始まりの端、0.5 が中央、1 が末尾の端です。まだ表示していない行の位置は見積もりです。

### `scrollToItem({ item, animated, viewPosition })`

値の行へ移ります。

### `scrollToOffset({ offset, animated })`

始まりからの位置(px)へ移ります。

## 制限

- 画面外へ出た行の中の状態は残りません。残す値は行の外の `state` に持ちます。
- 行の間隔は `gap` ではなく行の中身の余白か `ItemSeparatorComponent` で作ります。
- 行の位置の表は `items` が別の配列になったときに作り直します。同じ配列を書き換えず、新しい配列を渡します。
- `itemSize` を指定した行は、OS の文字サイズを大きくしても大きさが変わりません。

## React Native との違い

- `renderItem` は `{ item, index }` ではなく `(item, index)` を受け取ります。
- `getItemLayout` の代わりに `itemSize` を使います。`windowSize` の代わりは `overscan` です。
- `initialNumToRender`、`maxToRenderPerBatch`、`updateCellsBatchingPeriod`、`removeClippedSubviews` はありません。作る行は画面の大きさから決まります。
- `extraData` は不要です。state が変われば行を作り直します。
- `contentContainerStyle` はありません。`style` の `padding` を使います。
