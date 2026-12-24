# Input（入力欄）

文字を入力するための部品です。

```tsx
import { Input, state } from "velix";

const name = state("");

export default function App() {
	return (
		<Input
			value={name.value}
			placeholder="名前"
			onChange={(event) => {
				name.value = event.value;
			}}
		/>
	);
}
```

## 主な props

- `value`: 表示する文字です。
- `placeholder`: 入力前に薄く表示する文字です。
- `type`: `"text"`、`"password"`、`"number"`、`"email"`、`"url"`、`"tel"`、`"search"` のいずれかです。
- `onChange`: 入力が変わるたびに呼ばれます。新しい値は `event.value` です。以前の名前 `onInput` も使えます。

## 注意

- `value` を `state` から渡し、`onChange` で書き戻すと、入力の内容を画面と揃えられます。
- 複数行の入力は `TextArea` を使います。詳しくは [テキストエリア](text-area.md) を参照してください。

## 関連

- 入力の種類を選ぶ補助は [入力の補助](input-hints.md) を参照してください。
- フォームの検証は [フォーム](forms.md) を参照してください。

## 対応状況

対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。
