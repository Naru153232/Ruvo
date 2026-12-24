# 非同期の読み込み(useResource)

読み込みの結果、失敗、読み込み中をまとめて扱います。

```tsx
import { Button, Spinner, Text, View, useResource } from "velix";

export default function App() {
	const user = useResource(async () => "Sora", []);

	if (user.loading && user.data === undefined) {
		return <Spinner aria-label="読み込み中" />;
	}

	return (
		<View>
			<Text>{user.error ? "失敗しました" : user.data}</Text>
			<Button onPress={user.reload}>読み直す</Button>
		</View>
	);
}
```

第2引数の値が変わると読み直します。古い読み込みの結果は捨てます。読み込みの関数は `signal.aborted` で中止を確かめられます。通信そのものは止めません。
