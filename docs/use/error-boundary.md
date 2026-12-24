# エラー境界(ErrorBoundary)

子の描画で例外が出たとき、画面全体を止めずに代わりの表示にします。

```tsx
import { Button, ErrorBoundary, Text, View, state } from "velix";

const broken = state(false);

function Part() {
	if (broken.value) {
		throw new Error("失敗");
	}

	return <Button onPress={() => (broken.value = true)}>壊す</Button>;
}

export default function App() {
	return (
		<View>
			<ErrorBoundary
				fallback={(error, reset) => (
					<View>
						<Text>表示できませんでした</Text>
						<Button onPress={() => { broken.value = false; reset(); }}>やり直す</Button>
					</View>
				)}
				onError={(error) => console.error(error)}
			>
				<Part />
			</ErrorBoundary>
		</View>
	);
}
```

`reset()` を呼ぶと子を作り直します。子の state は最初の値に戻ります。

## 制限

- 受け止めるのは描画中の例外だけです。押下などのイベント、effect、非同期の処理の例外は受け止めません。
- `fallback` の中の例外は、外側のエラー境界に届きます。
