# 利用者が選ぶファイルを読み書きする

`velix/device` の `FilePicker` は、利用者が選んだ一件を読み、利用者が選んだ場所へ書き出します。アプリはファイルの場所を受け取らず、保存領域の権限も要りません。

```tsx
import { Button, Text, View, state } from "velix";
import { DeviceError, FilePicker } from "velix/device";

/** 画像を選び、同じ内容を別の場所に書き出す。 */
export default function App() {
	const status = state("未選択");

	/** 押下から呼び出す。 */
	async function copy() {
		try {
			const file = await FilePicker.pick({ kind: "image" });

			status.value = `${file.name} (${file.data.length} バイト)`;
			await FilePicker.save(file.name, file.data);
		} catch (error) {
			status.value = error instanceof DeviceError ? error.message : "失敗しました";
		}
	}

	return (
		<View>
			<Button onPress={() => { void copy(); }}>画像を写す</Button>
			<Text>{status.value}</Text>
		</View>
	);
}
```

- `pick` の種類は `any` (既定)、`image`、`text` です。一件は 4 MiB までで、超えると `too_large` です。
- どちらもボタンを押した処理から呼びます。閉じただけなら `cancelled` です。
- `save` の名前は候補です。`FileSystem` と同じ規則で、区切り文字や先頭の `.` は使えません。
- iOS、macOS、Android は OS の画面を使います。Web は選択とダウンロードになり、保存されたかは分かりません。Windows、Linux、ヘッドレスでは `isAvailable()` が `false` です。
- 試験には `velix/file-picker-mock` の `createFilePickerMock` を使います。

受け取った名前と内容は信頼せず、ログに残さないでください。アプリ内に残すには [FileSystem](../api/files.md) の `writeBytes` を使います。

## Windows と Linux

Windows と Linux も対応しました。Linux は XDG デスクトップポータルが必要です。画面はアプリのウィンドウに結び付きません。
