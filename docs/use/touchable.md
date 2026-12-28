# TouchableOpacity と TouchableHighlight

押している間だけ見た目が変わる箱です。`TouchableOpacity` は薄くなり、`TouchableHighlight` は背景色が変わります。初めの見た目はありません。

```tsx
import { Text, TouchableHighlight, TouchableOpacity } from "ruvo";

export default function App() {
	return (
		<>
			<TouchableOpacity activeOpacity={0.5} onPress={() => console.log("保存")}>
				<Text>保存</Text>
			</TouchableOpacity>
			<TouchableHighlight
				underlayColor="#bfdbfe"
				style={{ padding: 12, borderRadius: 8, backgroundColor: "#eff6ff" }}
				onPress={() => console.log("開く")}
			>
				<Text>開く</Text>
			</TouchableHighlight>
		</>
	);
}
```

[Pressable](pressable.md) と同じ props を使えます。違うのは次の点です。

- `style` は値だけです。状態から作る関数は書けません。
- `children` は Pressable と同じく、状態から中身を作る関数も書けます。

## TouchableOpacity の props

### `activeOpacity`

押している間の透明度です。離すと 0.15 秒で戻ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0.2` | すべて |

## TouchableHighlight の props

### `underlayColor`

押している間の背景色です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | `rgba(0, 0, 0, 0.12)` | すべて |

### `activeOpacity`

押している間の透明度です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

## ほかの方法

- 文字の色など、ほかの指定も変えるときは、[Pressable](pressable.md) の `style={({ pressed }) => ...}` を使います。
- `Button` などは、CSS の `:active` で見た目を変えられます。

## React Native との違い

- 子を複数書けます。
- `TouchableHighlight` は、箱そのものの背景色を `underlayColor` に変えます。既定値は薄い灰色で、`activeOpacity` の既定値は `1` です。
- `onShowUnderlay`、`onHideUnderlay`、`delayPressIn`、`delayPressOut` はありません。`onPressIn` と `onPressOut` を使います。
