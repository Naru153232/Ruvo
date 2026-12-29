# フォーム

`createForm` は、値、初期値、変更の有無、検証エラー、送信中の状態をまとめて持ちます。画面の部品は自由で、`value` や `checked` と変更の通知でつなぎます。

```tsx
import { Button, Checkbox, Input, Text, View, createForm } from "ruvo";

export default function App() {
	const form = createForm({
		initial: { name: "", agreed: false },
		validate: (values) => ({
			name: values.name ? undefined : "名前を入力してください",
			agreed: values.agreed ? undefined : "同意が必要です",
		}),
		onSubmit: async (values) => {
			console.log(values.name);
		},
	});

	return (
		<View gap={8}>
			<Input
				aria-label="名前"
				value={form.values.name}
				onChange={(event) => form.set("name", event.value)}
			/>
			<Text>{form.errors.name ?? ""}</Text>
			<Checkbox checked={form.values.agreed} onChange={(next) => form.set("agreed", next)}>
				<Text>同意する</Text>
			</Checkbox>
			<Text>{form.errors.agreed ?? ""}</Text>
			<Button disabled={form.submitting || !form.dirty} onPress={() => void form.submit()}>
				送信
			</Button>
		</View>
	);
}
```

| 名前 | 内容 |
|---|---|
| `values` / `initial` | 今の値と、変更の有無を調べる基準の値 |
| `dirty` | どれかの項目が基準の値と違う。`Object.is` で比べる |
| `errors` | `validate` が返した項目ごとの説明 |
| `submitting` | `onSubmit` の完了を待っている |
| `submitError` | `submit()` の中で `onSubmit` や `validate` が投げた値 |
| `set(name, value)` | 一つの項目を変える |
| `setValues(values)` | 複数の項目をまとめて変える |
| `setError(name, message?)` | 項目のエラーを置き換える。サーバーの検証の結果などに使う |
| `touched` | 入力を終えた項目。`field` でつないだ欄がフォーカスを失うと `true` |
| `field(name)` | 文字の欄につなぐ `value`、`onChangeText`、`onEndEditing` |
| `reset(initial?)` | 基準の値に戻す。引数を渡すと基準の値を置き換える |
| `validate()` | 今の値を調べ、問題がなければ `true` |
| `submit()` | 検証してから `onSubmit` を呼ぶ。送信できたら `true` |

- `<Input {...form.field("name")} />` のように、1 行で欄とつなげます。
- エラーは最初の `validate()` か `submit()` まで表示されず、その後は入力のたびに更新します。
- 送信中にもう一度 `submit()` を呼んでも、二重には送りません。`reset()` すると、それより前の送信の結果は状態に反映しません。`onSubmit` の処理そのものは中止しません。
- `createForm` はコンポーネントの中で、毎回同じ順序で呼びます。モジュール直下でも宣言できますが、開発中にそのファイルを保存すると値は戻ります。
- 基準の値は最初の呼び出しで決まります。後で `initial` が変わっても置き換わりません。
- 読み込んだ値を編集する場合は、`reset(読み込んだ値)` で基準にします。渡さなかった項目は、最初の `initial` では補いません。
- 数値の項目は、`event.value` の文字列をアプリで変換します。
- `Radio` は `checked={form.values.color === "red"}` と `onChange={() => form.set("color", "red")}` でつなぎます。
- `Select`、`DatePicker`、`TimePicker`、`Tab.View` と `Slider` は `value={form.values.項目}` と `onChange={(next) => form.set("項目", next)}` でつなぎます。
