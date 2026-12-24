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

## 入力の制限と最初のフォーカス

- `autoFocus` は、表示したときにフォーカスを移します。
- `readOnly` は、利用者が文字を変えられなくします。選択とコピーはできます。画面のキーボードは出ることがあります。
- `maxLength` は、利用者が入力できる長さの上限です。HTML と同じく UTF-16 の単位で数え、絵文字などの途中では切りません。日本語などの変換中は超えることがあり、確定するときに切り詰めます。アプリが `value` に入れた長い文字は切り詰めません。
