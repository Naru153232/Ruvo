# SwipeActions

一覧の行を横へ引くと、後ろから操作のボタンが出ます。子には一行分の中身を渡します。

```tsx
import { SwipeActions, Text, View } from "ruvo";

export default function App() {
	return (
		<View>
			<SwipeActions
				leading={[{ label: "既読", color: "#2563eb", onPress: () => {} }]}
				trailing={[
					{ label: "保管", onPress: () => {} },
					{ label: "削除", destructive: true, onPress: () => {} },
				]}
			>
				<Text style={{ padding: 16, "background-color": "#fff" }}>会議の連絡</Text>
			</SwipeActions>
		</View>
	);
}
```

[View の props](view.md) も使えます。

## Props

### `actionWidth`

ボタン一つの幅(px)。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `80` | すべて |

### `fullSwipe`

行の 6 割より大きく引いて離すと、端の操作をすぐに行います。`false` で止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `leading`

右へ引くと左に出る操作。左から順に並べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `SwipeAction[]` | `[]` | すべて |

### `onOpenChange`

開いたときと閉じたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(side: "leading" \| "trailing" \| null) => void` | なし | すべて |

### `trailing`

左へ引くと右に出る操作。左から順に並べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `SwipeAction[]` | `[]` | すべて |

`SwipeAction` は `label`、`onPress`、`icon`、`color`、`destructive`(赤)を持ちます。

## 動き

- 同時に開くのは一行だけです。開いた行の中身を押すと閉じます。
- 開いた後に `disabled` になるか、出ている側の操作がなくなると閉じます。操作の数や `actionWidth` が変わると、開いた幅も合わせます。
- 引けない人のために、同じ操作を読み上げの操作としても伝えます。iOS、Android、macOS で使えます。
- 中身の後ろにボタンを置くので、中身には背景色を付けてください。
- どの OS でも Ruvo が描きます。OS の同じ操作は、OS の表の行にしか付けられないためです。
