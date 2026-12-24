# 外部の URL を開く(Linking)

```tsx
import { Button, Linking, View } from "velix";

export default function App() {
	return (
		<View>
			<Button onPress={() => void Linking.openURL("https://example.com/")}>開く</Button>
		</View>
	);
}
```

- `https`、`http`、`mailto`、`tel`、`sms` だけを開けます。
- 押下の処理の中で、一回につき一度だけ呼べます。
- 空白や日本語を含む場合は `encodeURI` で符号化します。
- 開けなければ `DeviceError` で失敗します。iOS と Web では、開けたかどうかは分かりません。
- OS からアプリが受け取るリンクは `Router` の `linkPrefixes` です。
