# Button

押せる部品です。初めから灰色の背景と余白が付き、CSS で自由に変えられます。

```tsx
import { Button, View } from "ruvo";

export default function App() {
	return (
		<View gap={8}>
			<Button onPress={() => console.log("保存")}>保存する</Button>
			<Button title="送信する" color="#2563eb" onPress={() => console.log("送信")} />
			<Button disabled>使えません</Button>
		</View>
	);
}
```

[View の props](view.md) に加えて、次の props を使えます。`onPress`、`disabled`、`onLongPress`、`hitSlop` なども View と同じです。

## Props

### `children`

中に置く文字か要素です。中の文字が、読み上げる名前になります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ReactNode` | なし | すべて |

### `color`

背景の色です。文字は白になります。`style` に書いた色が勝ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 灰色 | すべて |

### `title`

ボタンの文字です。`children` があれば `children` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## 状態ごとの見た目

CSS の `:hover`、`:active`、`:focus-visible`、`:disabled` で指定します。

```css
.save:active {
	opacity: 0.7;
}
```

状態で中身も変えるときや、初めの見た目がいらないときは [Pressable](pressable.md) を使います。
押している間の透明度や背景色を props で指定するときは [TouchableOpacity と TouchableHighlight](touchable.md) を使います。

## React Native との違い

- `color` は、どの OS でも背景の色です。React Native の iOS では文字の色になります。
- `touchSoundDisabled` はありません。Ruvo は押したときに音を鳴らしません。
- `hasTVPreferredFocus` はありません。テレビにはまだ対応していません。
