# 長い一覧 (VirtualList)

`VirtualList` は、見えている行と前後の数行だけを作ります。テストと画面確認は行っていません。

## 行の大きさがそろっている一覧

```tsx
import { Text, VirtualList } from "velix";

export default function App() {
	const items = Array.from({ length: 10000 }, (_, i) => `項目 ${i + 1}`);

	return <VirtualList items={items} itemSize={44} height={400} renderItem={(item) => <Text>{item}</Text>} />;
}
```

## 行ごとに大きさが違う一覧

`itemSize` を省略すると、行は中身の大きさになります。表示した行から順に大きさが確定し、
それより前の行の大きさが分かっても、見えている位置は動きません。
まだ表示していない行は `estimatedItemSize`(省略時は 44)で見積もるため、スクロールできる量は読み進めると変わります。

## 横向き

`horizontal` を指定すると横に並びます。`itemSize` は幅になり、一覧の大きさは `width` か CSS で決めます。

## 属性

| 属性 | 内容 |
| --- | --- |
| `items` / `renderItem` | 一覧の値と、1行分を作る関数 |
| `keyOf` | 行を見分ける値。並べ替えや先頭への追加がある一覧では指定する |
| `itemSize` | 全行で同じ大きさ(px)。はみ出す中身は切り取る |
| `estimatedItemSize` | 大きさが違う行の見積もり(px) |
| `horizontal` | 横向き |
| `height` / `width` | 一覧の大きさ(px)。省略すると CSS か親で決める |
| `overscan` | 前後に余分に作る行の数。省略時は 4 |

## 制限

- 画面外へ出た行の中の状態は残りません。残す値は行の外の `state` に持ちます。
- 行の間隔は `gap` ではなく行の中身の余白で作ります。
- 行の位置の表は `items` が別の配列になったときに作り直します。同じ配列の中身を書き換えず、新しい配列を渡します。
- `itemSize` を指定した行は、OS の文字サイズを大きくしても大きさが変わりません。

## 続きの読み込みと空の表示

`onEndReached` は末尾の行が見えたときに呼びます。件数が変わるまで、二度は呼びません。早めに呼ぶには `endReachedThreshold` に残りの行の数を指定します。`empty` は `items` が空のときに表示します。
