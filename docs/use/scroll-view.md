# ScrollView

中身が収まらないときにスクロールします。大きさは親か CSS で決めます。子は縮みません。[View の props](view.md) をすべて使えます。

```tsx
import { ScrollView, Text } from "ruvo";

<ScrollView style={{ height: 200 }} contentContainerStyle={{ padding: 16 }}>
	<Text>長い内容</Text>
</ScrollView>;
```

## Props

### `alwaysBounceHorizontal / alwaysBounceVertical`

中身が収まる向きにも引けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS |

### `bounces`

端より先へ引けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | iOS、Android、macOS |

### `centerContent`

中身が枠より小さいときに中央に置きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS、Windows、Linux、Web |

### `contentContainerStyle`

子をまとめる内側の枠の指定です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Style` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `contentOffset`

中身の位置(px)です。値を変えるたびに移ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ x?: number; y?: number }` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `decelerationRate`

指を離した後の慣性の弱まり方です。数値は 1 ミリ秒ごとに残る速さの割合です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"normal" \| "fast" \| number` | `"normal"` | iOS、Android、macOS、Windows、Linux、Web(macOS のトラックパッドと Web の慣性は OS が決めます) |

### `disableIntervalMomentum`

1 回の操作で隣の止まる位置までしか進みません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS、Windows、Linux、Web |

### `horizontal`

横に並べて横へスクロールします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS、Windows、Linux、Web |

### `indicatorStyle`

スクロールバーの色です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"default" \| "black" \| "white"` | `"default"` | iOS、Android、macOS、Windows、Linux、Web |

### `keyboardDismissMode`

指で動かし始めたらキーボードを閉じます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"none" \| "on-drag"` | `"none"` | iOS、Android |

### `onContentSizeChange`

中身の大きさが決まったときと変わったときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(width: number, height: number) => void` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `onMomentumScrollBegin / onMomentumScrollEnd`

指を離した後の慣性か、ページや `snapTo…` の位置への動きが、始まったときと止まったときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: ScrollEvent) => void` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `onScroll`

位置が変わるたびに呼びます。`event.left` と `event.top` が位置です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: ScrollEvent) => void` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `onScrollBeginDrag / onScrollEndDrag`

指で動かし始めたときと離したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: ScrollEvent) => void` | なし | 指で触れる環境 |

### `overScrollMode`

`never` は引けなくします。`always` は中身が収まっても縦に引けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"auto" \| "always" \| "never"` | `"auto"` | iOS、Android、macOS |

### `pagingEnabled`

枠の大きさごとに止めます。途中で触れたり、OS に指を取られたり、画面を回したりしても、ページの位置に戻ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS、Windows、Linux、Web(マウスのホイールでは止めません) |

### `persistentScrollbar`

スクロールバーを出したままにします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、macOS、Windows、Linux、Web |

### `scrollEnabled`

指やホイールで動かせるようにします。`ref` の操作はいつでも動きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | iOS、Android、macOS、Windows、Linux、Web |

### `showsHorizontalScrollIndicator / showsVerticalScrollIndicator`

スクロールバーを出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | iOS、Android、macOS、Windows、Linux、Web |

### `snapToAlignment`

`snapToInterval` の位置を枠のどこに合わせるかです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"start" \| "center" \| "end"` | `"start"` | iOS、Android、macOS、Windows、Linux、Web |

### `snapToInterval`

この間隔(px)ごとに止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `snapToOffsets`

これらの位置(px)で止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number[]` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `snapToStart / snapToEnd`

`false` にすると、指定した位置の外では自由に止まります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | iOS、Android、macOS、Windows、Linux、Web |

### `stickyHeaderIndices`

この番号の子を上端に残します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number[]` | なし | iOS、Android、macOS、Windows、Linux、Web |

## ref の操作

### `flashScrollIndicators()`

スクロールバーを少しの間出します。

### `scrollTo({ x, y, animated })`

指定した位置へ移ります。`animated` を `true` にすると滑らかに移ります(省略時はすぐに移ります)。

### `scrollToEnd({ animated })`

下端と右端へ移ります。

## React Native との違い

- `ref` の `scrollTo` と `scrollToEnd` は、既定ではすぐに移ります。
- 引いて更新は `refreshControl` ではなく [RefreshView](refresh.md) を使います。
- 拡大(`maximumZoomScale` など)、`contentInset` 系の iOS 固有の props は未対応です。余白は `contentContainerStyle` の `padding` で指定します。
- `nestedScrollEnabled` はありません。入れ子のスクロールは常に動きます。
- `keyboardShouldPersistTaps` はありません。入力欄の外を押すとキーボードが閉じ、押した先も反応します。
- `scrollEventThrottle` はありません。
- `StickyHeaderComponent`、`invertStickyHeaders`、`stickyHeaderHiddenOnScroll` は未対応です。

## 各環境の標準の動きとの差

スクロールは全環境で共通の Engine が処理します。次の表はソースの確認によるもので、実機や画面では確かめていません。

| 動き | 現状 |
|---|---|
| 指でのドラッグと慣性 | 対応。減速は全環境で同じ式を使い、iOS や Android の標準とは一致しない |
| 端での跳ね返り | iOS は指とトラックパッド、macOS はトラックパッドで対応。中身が収まる向きには動かない |
| 端で伸びる表示 | Android で対応。中身全体を同じ割合で広げるので、標準の伸び方とは一致しない |
| スクロールバー | 動かしている間だけ重ねて描き、止まると消える。マウスでつかむ操作は未対応 |
| ホイールとトラックパッド | 対応。macOS と Web の慣性は OS が送る移動量による。iPad の慣性は指と同じ式を使う |
| 矢印、PageUp、PageDown、空白、Home、End | 対応。入力欄にフォーカスがある間と、アプリがキーを使ったときは動かない |
| キーボードで隠れる入力欄 | 入力欄が見える位置までスクロールする |
| 縦横の方向の固定 | 対応。動きの大きい向きに固定する。縦横の両方に動く要素を斜めに動かしたときは固定しない |

`scroll` で受け取る位置は、端より先へ引いている間も範囲の中の値です。中身が縮んで位置が変わったときにも届きます(入力欄を除く)。OS の「視差効果を減らす」設定では、跳ね返りとキーでの滑らかな移動を行いません。
