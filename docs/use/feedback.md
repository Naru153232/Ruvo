# 通知、警告、操作の一覧(showToast、Alert、ActionSheet)

イベントの処理から呼び出して表示します。画面の外枠の中に `<FeedbackHost />` を一つ置いてください。OS の表示がないときと、`showToast` に使います。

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

`alertDialog({ title, message })` は閉じるまで待ちます。通知も警告も、順番に一つずつ表示します。Ruvo が描くときは、`FeedbackHost` がない間は表示されず、`await` は待ち続けます。

ボタンを自由に決めるときは `Alert`、操作の一覧には `ActionSheet` を使います。

```tsx
import { ActionSheet, Alert, promptDialog } from "ruvo";

Alert.alert("保存しますか", "閉じると変更が消えます", [
	{ text: "やめる", style: "cancel" },
	{ text: "保存しない", style: "destructive", onPress: () => {} },
	{ text: "保存", onPress: () => {} },
]);

const chosen = await ActionSheet.show({
	title: "写真",
	actions: [{ label: "共有" }, { label: "削除", destructive: true }],
});
const name = await promptDialog({ title: "名前", defaultValue: "無題" });
```

## OS の表示

| 表示 | iOS | macOS | Android | Windows | Linux、Web |
|---|---|---|---|---|---|
| 警告、確認、入力 | `UIAlertController` | `NSAlert` | `AlertDialog` | `TaskDialog`。入力は Win32 のダイアログ | Ruvo が描く |
| `ActionSheet` | `UIAlertController`。iPhone は OS の標準の位置、iPad は吹き出し | `NSAlert` | Ruvo が描く(標準の部品がない) | `TaskDialog` | Ruvo が描く |
| `showToast` の既定の背景 | iOS 26 以降は Liquid Glass。それ以前は Ruvo がぼかす | Ruvo が描く | Ruvo が描く | Ruvo が描く | Ruvo が描く |

警告、確認、入力、操作の一覧は `native: false` を渡すと Ruvo が描きます。短い通知の背景は `glass` で選びます。実機では未確認です。

OS の表示では、タイトル、本文、ボタン名などはそれぞれ UTF-8 で 16 KiB までです。ボタンはキャンセルを含めて 256 個までです。`ActionSheet` にはキャンセルが自動で加わるので、操作は 255 個まで指定できます。上限を超えた依頼は選ばずに閉じた扱いになり、次の依頼に進みます。

## 指定

### `showToast(message, options)`

画面のキーボードが出ている間は、下の通知をキーボードの上に表示します。

返す関数を呼ぶと、時間の前に通知を消します。

| 名前 | 型 | 既定値 |
|---|---|---|
| `duration` | `number`(ミリ秒) | `3000` |
| `position` | `"top" \| "center" \| "bottom"` | `"bottom"` |
| `glass` | `boolean \| "regular" \| "clear"` | iOS では `true`、ほかは `false` |
| `style` | `Style` | なし |

`showToast("保存しました")` は iPhone と iPad でガラスの背景を使います。
`true` と `"regular"` は標準のガラスです。背景をより透かすには `{ glass: "clear" }` を渡します。
ガラスの通知は後ろの操作を妨げず、明るい配色では濃い文字、暗い配色では明るい文字を使います。

背景には [GlassView](glass-view.md) を使います。iOS 26 と macOS 26 以降で OS のガラスを使える場合は、文字をその手前に描きます。ほかの環境や別のガラスと重なる場合は Ruvo が背景をぼかします。
`style` の背景色はガラスに重ねる色になります。従来の濃い背景と白い文字を使う場合や、背景、枠線、影を自分で描きたい場合は `showToast("保存しました", { glass: false })` と指定します。

### `Alert.alert(title, message, buttons, options)` と `Alert.prompt(…)`

`buttons` は `{ text, onPress, style }` の配列です。`style` は `"default"`、`"cancel"`、`"destructive"` です。省略すると `OK` だけを出します。`options` は `cancelable`(既定値 `true`)、`onDismiss`、`native` です。`Alert.prompt` の `onPress` は、入力した文字を受け取ります。

### `ActionSheet.show(options)`

選んだ操作の番号を返します。選ばずに閉じると `null` です。`onPress` や `onCancel` がその場で例外を投げると、返した Promise はその例外で失敗します。

| 名前 | 型 | 既定値 |
|---|---|---|
| `actions` | `{ label, onPress, destructive, disabled }[]` | 必須 |
| `title`、`message` | `string` | なし |
| `cancelLabel` | `string` | `キャンセル` |
| `anchor` | `{ x, y }`。iPad で吹き出しが指す位置 | 画面の中央 |
| `onCancel` | `() => void` | なし |

### `alertDialog(options)`、`confirmDialog(options)`、`promptDialog(options)`

`promptDialog` は入力した文字を返し、やめると `null` です。`defaultValue`、`placeholder`、`secure` も指定できます。

| 名前 | 型 | 既定値 |
|---|---|---|
| `title` | `string` | 必須 |
| `message` | `string` | なし |
| `okLabel` | `string` | `OK` |
| `cancelLabel`(`confirmDialog`) | `string` | `キャンセル` |
| `cancelable` | `boolean`。`false` は背景や戻る操作で閉じない | `true` |
| `destructive` | `boolean`。進むボタンを赤い文字にする | `false` |

## React Native との違い

`Alert`、`ActionSheetIOS`、`ToastAndroid` にあたります。`Alert.prompt` は iOS 以外でも使えます。Android では、ボタンが 4 つ以上の `Alert` は一覧になります。
