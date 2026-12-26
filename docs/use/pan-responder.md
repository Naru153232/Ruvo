# PanResponder

指の動いた量と速さを数えながら、操作を受け持ちます。引いて動かすカードや、払って閉じる画面に使います。

```tsx
import { PanResponder, View, useRef, useState } from "ruvo";

export default function App() {
	const [x, setX] = useState(0);
	const start = useRef(0);
	const pan = useRef(
		PanResponder.create({
			onMoveShouldSetPanResponder: (_, { dx }) => Math.abs(dx) > 4,
			onPanResponderMove: (_, { dx }) => setX(start.current + dx),
			onPanResponderRelease: (_, { dx }) => {
				start.current += dx;
			},
		}),
	).current;

	return (
		<View
			{...pan.panHandlers}
			style={{ width: 80, height: 80, backgroundColor: "#2563eb", transform: `translateX(${x}px)` }}
		/>
	);
}
```

`PanResponder.create(callbacks)` の戻り値の `panHandlers` を、`View` などに渡します。受け持つ順番は [View](view.md#指の操作の受け持ちの流れ) と同じです。

## create に渡す関数

### `onMoveShouldSetPanResponder`

指が動くたびに、受け持つかを返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => boolean` | `false` | すべて |

### `onMoveShouldSetPanResponderCapture`

同じ問いを、外側の要素から先に尋ねます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => boolean` | `false` | すべて |

### `onPanResponderEnd`

指が1本離れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => void` | なし | すべて |

### `onPanResponderGrant`

受け持ち始めたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => void` | なし | すべて |

### `onPanResponderMove`

指が動いたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => void` | なし | すべて |

### `onPanResponderReject`

ほかの要素が譲らなかったときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => void` | なし | すべて |

### `onPanResponderRelease`

すべての指が離れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => void` | なし | すべて |

### `onPanResponderStart`

受け持つ間に、指が触れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => void` | なし | すべて |

### `onPanResponderTerminate`

ほかの要素か OS に操作を取られたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => void` | なし | すべて |

### `onPanResponderTerminationRequest`

ほかの要素に譲るかを返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => boolean` | `true` | すべて |

### `onStartShouldSetPanResponder`

触れたときに、受け持つかを返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => boolean` | `false` | すべて |

### `onStartShouldSetPanResponderCapture`

同じ問いを、外側の要素から先に尋ねます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent, gestureState: PanResponderGestureState) => boolean` | `false` | すべて |

## gestureState

| 名前 | 内容 |
|---|---|
| `stateID` | 操作ごとの番号 |
| `moveX`、`moveY` | 最後に動いた位置。画面の左上から数えます |
| `x0`、`y0` | 受け持ち始めた位置 |
| `dx`、`dy` | 受け持ち始めてから動いた量(px) |
| `vx`、`vy` | 速さ(px/ミリ秒)。離した通知では、最後に動いたときの値です |
| `numberActiveTouches` | 触れている指の数 |

指が2本以上あるときは、指の中心の動きを数えます。

## React Native との違い

- `onShouldBlockNativeResponder` はありません。受け持つ間は、いつもスクロールを止めます。
- `getInteractionHandle` はありません。
