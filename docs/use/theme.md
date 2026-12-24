# テーマ(createTheme)

明るい配色と暗い配色の値をまとめます。`mode` が `system` の間は端末の設定に従います。

```tsx
import { Button, Text, View, createTheme } from "velix";

const theme = createTheme({
	light: { background: "#ffffff", text: "#111827" },
	dark: { background: "#111827", text: "#f9fafb" },
});

export default function App() {
	const colors = theme.use();

	return (
		<View style={{ backgroundColor: colors.background, color: colors.text }}>
			<Text>本文</Text>
			<Button onPress={() => theme.setMode("dark")}>暗くする</Button>
		</View>
	);
}
```

`theme.use()` は Hook と同じく、コンポーネントの中で毎回同じ順序で呼びます。選んだ `mode` は保存されません。保存する場合は [persisted](persisted.md) を使います。
