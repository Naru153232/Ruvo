# データベース(openDatabase)

JSON の行を表に保存し、キーで取り出すか、条件で探します。

```tsx
import { Button, Text, View, openDatabase, state } from "velix";

type Task = { title: string; done: boolean; order: number };

const tasks = openDatabase("app").table<Task>("tasks");
const open = state(0);

/** 追加して、残りの件数を数える。 */
async function add() {
	await tasks.put(String(Date.now()), { title: "牛乳", done: false, order: Date.now() });
	open.value = await tasks.count((task) => !task.done);
}

export default function App() {
	return (
		<View>
			<Text>残り {open.value} 件</Text>
			<Button onPress={() => void add()}>追加</Button>
		</View>
	);
}
```

`find({ where, orderBy, descending, offset, limit })` は `{ id, value }` の配列を返します。ほかに `get`、`delete`、`clear` があります。

## 制限

- 表一つが一つのファイルです。上限は 256 KiB で、書くたびに全体を保存します。
- 索引、結合、複数の表をまたぐ取り消しはありません。
- [FileSystem](../api/files.md) が使えない環境では失敗します。テストでは `openDatabase("app", createMemoryFileSystem())` を使えます。
- 秘密の値は [SecureStorage](secure-storage.md) に保存します。
