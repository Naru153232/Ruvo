# 連絡先を使う (iOS、Android)

`ruvo/contacts` の `Contacts` で、連絡先を探したり、追加したり、OS の選択画面で選んでもらったりします。

```tsx
/** 選んだ人の名前と電話番号を表示する。 */
import { Button, Text, View, state } from "ruvo";
import { Contacts } from "ruvo/contacts";

export default function App() {
	const label = state("未選択");

	/** 選択画面は許可がなくても使える。押下の中で、最初の await より前に呼ぶ。 */
	async function choose() {
		try {
			const person = await Contacts.pick();
			label.value = `${person.familyName ?? ""} ${person.givenName ?? ""} ${person.phones?.[0]?.value ?? ""}`;
		} catch (error) {
			label.value = "選びませんでした";
		}
	}

	return (
		<View>
			<Button onPress={() => { void choose(); }}>連絡先を選ぶ</Button>
			<Text>{label.value}</Text>
		</View>
	);
}
```

| 呼び出し | 結果 |
|---|---|
| `status()` / `requestAccess()` | 許可の状態 / 許可画面を出して許可されたか |
| `query({ search?, limit? })` | 名前で探す。既定 100 件、最大 1000 件 |
| `get(id)` | 一件。なければ null |
| `create(input)` / `update(id, input)` | `{ id }`。`phones` と `emails` は文字列の配列 |
| `remove(id)` | 消したら true |
| `pick()` | OS の選択画面で選んだ一件 |

まだ尋ねていなければ、読み書きの呼び出しが許可画面を出します。読み取りには許可が要ります (`limited` は利用者が選んだ連絡先だけ)。追加、更新、削除には完全な許可が要ります。メモの項目は OS の特別な権限が要るため扱いません。

## Android

呼び方と結果の形は iOS と同じです。権限 (`READ_CONTACTS`、`WRITE_CONTACTS`) は、`ruvo/contacts` を import したアプリのマニフェストにだけ書きます。

- `status()` は `authorized`、`denied`、`notDetermined` のどれかです。
- 一度断られると、尋ね直しません。利用者が OS の設定で許可します。
- `pick()` は許可がなくても使えますが、そのときは `id` と `givenName` (表示名) だけを返します。電話番号なども要るときは、先に `requestAccess()` を呼びます。
- 追加した連絡先は、端末の中に保存します。
- `ruvo dev android` では、起動のたびに前の許可を取り消します。
- 実機では未確認です。
