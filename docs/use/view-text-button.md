# View、Text、Button

画面の基本の部品です。`velix` から読み込みます。

```tsx
import { View, Text, Button } from "velix";

export default function App() {
	return (
		<View className="card">
			<Text className="title">こんにちは</Text>
			<Button className="action" onPress={() => console.log("押されました")}>
				押す
			</Button>
		</View>
	);
}
```

## 部品

| 部品 | 役割 | 主な props |
|---|---|---|
| `View` | 箱。子要素を並べます | `className`、`style` |
| `Text` | 文字を表示します | `className`、`style` |
| `Button` | 押せる部品です | `onPress`、`onClick`、`className`、`style` |

- `onPress` は押したときに呼ばれます。
- `className` は CSS のクラス名を指定します。詳しくは [スタイル](styles.md) を参照してください。
- 文字は `Text` の中に書きます。`Button` の中の文字は、ボタンの表示名になります。

## 関連

- 入力欄は [入力](input.md) を参照してください。
- 並べ方と余白は [レイアウト](layout.md) を参照してください。

## 対応状況

対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。
