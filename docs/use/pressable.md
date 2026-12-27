# Pressable

押せる箱です。押している、マウスが上にある、フォーカスがある、の状態で、見た目と中身を変えられます。初めの見た目はありません。

```tsx
import { Pressable, Text } from "ruvo";

export default function App() {
	return (
		<Pressable
			role="button"
			hitSlop={8}
			onPress={() => console.log("押されました")}
			style={({ pressed }) => ({
				padding: 12,
				borderRadius: 8,
				backgroundColor: pressed ? "#bfdbfe" : "#eff6ff",
			})}
		>
			{({ pressed }) => <Text>{pressed ? "押しています" : "押す"}</Text>}
		</Pressable>
	);
}
```

[View の props](view.md) に加えて、次の props を使えます。`onPress`、`onPressIn`、`onPressOut`、`onLongPress`、`onHoverIn`、`onHoverOut`、`delayLongPress`、`disabled`、`hitSlop`、`pressRetentionOffset` は View と同じです。

`accessible` と `focusable` は、初めから `true` です。

## Props

### `children`

中身か、状態から中身を作る関数です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ReactNode \| ((state: PressableState) => ReactNode)` | なし | すべて |

### `delayHoverIn`

マウスが乗ってから `onHoverIn` を呼ぶまでの時間(ミリ秒)です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | すべて |

### `delayHoverOut`

マウスが外れてから `onHoverOut` を呼ぶまでの時間(ミリ秒)です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | すべて |

### `style`

スタイルか、状態からスタイルを作る関数です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Style \| ((state: PressableState) => Style)` | なし | すべて |

押した見た目に合わせて中身を別の要素に入れ替えても、押す操作は続きます。

## PressableState

| 名前 | 型 | 内容 |
|---|---|---|
| `pressed` | `boolean` | 押しているか |
| `hovered` | `boolean` | マウスが上にあるか |
| `focused` | `boolean` | フォーカスがあるか |

## React Native との違い

- `pressRetentionOffset` の既定値は `0` です。React Native では下に 30、左右と上に 20 です。
- `android_ripple` はありません。`style` の関数か、CSS の `:active` で見た目を変えます。
- `android_disableSound` はありません。Ruvo は押したときに音を鳴らしません。
- `unstable_pressDelay` と `testOnly_pressed` はありません。
- `hovered` と `focused` は Ruvo で足した状態です。
