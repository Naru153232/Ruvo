# 文字とリンクを共有する

`velix/device` の `Share.open()` は、OS かブラウザの共有画面を開きます。

## 最小の例

次の例は代役を使い、共有画面を開きません。実際に共有するときは、代役の代わりに `import { Share } from "velix/device"` を使います。

```tsx
/** 共有する内容が正しく渡ることを、画面の文字で確かめる。 */
import { Button, Text, View, state } from "velix";
import { DeviceError } from "velix/device";
import { createShareMock } from "velix/share-mock";

const message = state("未共有");
const share = createShareMock(({ text }) => { message.value = `渡した文字: ${text}`; });

/** 押下一回につき一度だけ共有を始める。 */
export default function App() {
	/** 閉じただけの場合も、失敗と区別して知らせる。 */
	async function open() {
		try {
			await share.open({ title: "散歩", text: "桜が咲いていました", url: "https://example.com/" });
		} catch (error) {
			message.value = error instanceof DeviceError ? error.message : "処理に失敗しました";
		}
	}

	return (
		<View>
			<Button onPress={() => { void open(); }}>共有する</Button>
			<Text>{message.value}</Text>
		</View>
	);
}
```

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `Share.isAvailable()` | 共有画面を開ける環境か |
| `await Share.open({ title, text, url })` | 内容を渡したら完了する。`text` か `url` のどちらかが必要 |

`title` は 256 バイト、`text` は 64 KiB、`url` は 8 KiB までです。`url` は https だけを受け付けます。`onPress` などの処理の中で、最初の `await` より前に呼びます。

| `DeviceError.code` | 意味 |
|---|---|
| `unavailable` | 共有画面がない |
| `denied` | 押下の外で呼んだ、背面にいる、またはブラウザが拒否した |
| `cancelled` | 共有せずに閉じた、またはアプリが中止した |
| `busy`、`invalid`、`too_large`、`io` | 別の画面が開いている、内容の指定が不正、その他の失敗 |

## 対応状況と制限

- Web は安全な接続で `navigator.share` を持つブラウザだけが対象です。中止しても、開いた画面は利用者が閉じるまで残ります。
- ヘッドレスでは `isAvailable()` が `false` です。Android は共有先が選ばれると完了し、一覧を閉じると `cancelled` になります。
- iOS は OS の共有画面、macOS はマウスの位置に開く共有の一覧を使います。macOS では共有先を選んだ時点で完了し、その先の画面で取り消しても分かりません。
- 共有先で送信や保存が済んだかどうかは分かりません。画像とファイルは渡せません。

[設計判断](../decisions/services.md) ・ [文字列のコピー](../api/device.md)
