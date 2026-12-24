# 連絡先を使う (iOS)

`velix/contacts` の `Contacts` で、連絡先を探したり、追加したり、OS の選択画面で選んでもらったりします。

```tsx
/** 選んだ人の名前と電話番号を表示する。 */
import { Button, Text, View, state } from "velix";
import { Contacts } from "velix/contacts";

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
