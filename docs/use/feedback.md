# 通知と確認の画面(showToast、confirmDialog、alertDialog)

画面の外枠の中に `<FeedbackHost />` を一つ置くと、イベントの処理から呼び出せます。

```tsx
import { Button, FeedbackHost, View, confirmDialog, showToast } from "ruvo";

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

## 指定

### `showToast(message, options)`

返す関数を呼ぶと、時間の前に通知を消します。

| 名前 | 型 | 既定値 |
|---|---|---|
| `duration` | `number`(ミリ秒) | `3000` |
| `position` | `"top" \| "center" \| "bottom"` | `"bottom"` |
| `style` | `Style` | なし |

### `alertDialog(options)` と `confirmDialog(options)`

| 名前 | 型 | 既定値 |
|---|---|---|
| `title` | `string` | 必須 |
| `message` | `string` | なし |
| `okLabel` | `string` | `OK` |
| `cancelLabel`(`confirmDialog`) | `string` | `キャンセル` |
| `cancelable` | `boolean`。`false` は背景や戻る操作で閉じない | `true` |
| `destructive` | `boolean`。進むボタンを赤い文字にする | `false` |

## React Native との違い

`Alert` と `ToastAndroid` にあたります。どの OS でも Ruvo が描きます。`Alert` の3つ以上のボタンはありません。`Dialog` を使ってください。
