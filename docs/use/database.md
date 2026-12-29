# データベース(openDatabase)

JSON の行を表に保存し、キーで取り出すか、条件で探します。

```tsx
import { Button, Text, View, openDatabase, state } from "ruvo";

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
- 操作のたびに表を読み直します。標準の保存先は、読み込んだ後に他のタブやプロセスが書き込んでいたら、新しい内容に操作を適用し直します。同じ行への書き込みは後で確定した値が残ります。競合が続くと `busy` で失敗します。
- 保存済みの行の要素が不足している場合、ID が重複している場合、数値が桁あふれしている場合は、元ファイルを変更せず `corrupt` を返します。
- 独自の `TextFileSystem` を複数の実行環境で共有する場合は、比較と書き込みが一つの操作になるよう `compareAndSwapText` を実装してください。省略した場合、同じ実行環境で同じ保存先オブジェクトを使う操作だけが直列になります。
- 索引、結合、複数の表をまたぐ取り消しはありません。
- [FileSystem](../api/files.md) が使えない環境では失敗します。テストでは `openDatabase("app", createMemoryFileSystem())` を使えます。
- 秘密の値は [SecureStorage](secure-storage.md) に保存します。
