# 通知と確認の画面(showToast、confirmDialog、alertDialog)

画面の外枠の中に `<FeedbackHost />` を一つ置くと、イベントの処理から呼び出せます。

```tsx
import { Button, FeedbackHost, View, confirmDialog, showToast } from "velix";

/** 確認してから知らせる。 */
async function remove() {
	if (await confirmDialog({ title: "削除しますか", okLabel: "削除" })) {
		showToast("削除しました");
	}
}

export default function App() {
	return (
		<View>
			<Button onPress={() => void remove()}>削除</Button>
			<FeedbackHost />
		</View>
	);
}
```

`alertDialog({ title, message })` は閉じるまで待ちます。通知も確認の画面も、順番に一つずつ表示します。`FeedbackHost` がない間は表示されず、`await` は待ち続けます。
