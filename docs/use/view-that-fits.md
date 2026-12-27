# ViewThatFits と TimelineView

`ViewThatFits` は子のうち枠に入る最初のものを、`TimelineView` は一定の間隔で作り直した中身を見せます。

```tsx
import { Button, Row, Text, TimelineView, View, ViewThatFits } from "ruvo";

export default function App() {
	return (
		<View gap={12} padding={16}>
			<ViewThatFits>
				<Row gap={8}><Button title="新しいメモを作る" /><Button title="写真を読み込む" /></Row>
				<View gap={8}><Button title="メモ" /><Button title="写真" /></View>
			</ViewThatFits>
			<TimelineView interval={1000}>
				{(date) => <Text>{date.toLocaleTimeString()}</Text>}
			</TimelineView>
		</View>
	);
}
```

`ViewThatFits` は子を順に置いて大きさを測るので、大きい順に書きます。どれも入らないときは最後の子を枠に合わせて縮めます。隠れている子の中身の大きさが変わっても選び直します。そのために、選ばない子も見えない場所に作ったままにします。それらは押せず、読み上げませんが、effect は動きます。`TimelineView` はアプリが背景にある間と、画面の外へ出ている間は描き直しません。[View の props](view.md) も使えます。

## Props

### `axis`

`ViewThatFits` が入るかを調べる向き。`vertical` は枠の高さを指定して使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"horizontal" \| "vertical"` | `"horizontal"` | すべて |

### `interval`

`TimelineView` の描き直す間隔(ミリ秒)。16 より短くはしません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `paused`

`TimelineView` を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `children`

`ViewThatFits` は候補の並び。`TimelineView` は日時を受け取って中身を返す関数です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child / (date: Date) => Child` | なし | すべて |
