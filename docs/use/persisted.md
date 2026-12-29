# 保存する状態(persisted)

JSON にできる値を `Storage` に保存し、次の起動でも使います。

```tsx
import { Button, Text, View, persisted } from "ruvo";

const count = persisted("count", 0);

export default function App() {
	return (
		<View>
			<Text>{count.ready ? count.value : "読み込み中"}</Text>
			<Button onPress={() => (count.value += 1)}>増やす</Button>
		</View>
	);
}
```

- ファイルの直下で、キーごとに一度だけ作ります。
- 代入した順に保存します。`effect` がその場で値を補正した場合は、補正後の値が最後に残ります。配列やオブジェクトは、中身を変えずに新しい値を代入します。
- 失敗は `error` に残ります。保存先がない環境では最初の値を使います。
- 形の確認はしません。保存する形を変えるときはキーも変えてください。
- 秘密の値は保存せず、[SecureStorage](secure-storage.md) を使います。
