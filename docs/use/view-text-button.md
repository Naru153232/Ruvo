# View、Text、Button

画面の基本の部品です。`ruvo` から読み込みます。

```tsx
import { View, Text, Button } from "ruvo";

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

| 部品 | 役割 |
|---|---|
| [`View`](view.md) | 箱。子要素を並べます。すべての部品で使える props もここにあります |
| [`Text`](text.md) | 文字を表示します |
| [`Button`](button.md) | 押せる部品です |
| [`Pressable`](pressable.md) | 状態で見た目を変えられる、押せる箱です |
| [`TouchableOpacity` / `TouchableHighlight`](touchable.md) | 押している間、透明度や背景色が変わる箱です |

- 文字は `Text` の中に書きます。`Button` の中の文字は、ボタンの表示名になります。
- 入力欄は [Input](input.md)、並べ方と余白は [レイアウト](layout.md) を参照してください。
