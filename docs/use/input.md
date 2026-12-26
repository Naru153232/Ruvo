# Input

1 行の文字を入力する部品です。複数行は [TextArea](text-area.md) を使います。

```tsx
import { Input, state } from "ruvo";

const name = state("");

export default function App() {
	return (
		<Input
			value={name.value}
			placeholder="名前"
			returnKeyType="done"
			onChangeText={(text) => (name.value = text)}
			onSubmitEditing={() => console.log(name.value)}
		/>
	);
}
```

[View の props](view-text-button.md) に加えて、次の props を使えます。

## Props

### `allowFontScaling`

OS の文字サイズの設定を反映するかを指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | true | すべて |

### `autoCapitalize`

自動で大文字にする所です。詳しくは [入力の補助](input-hints.md) を参照してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"none" \| "sentences" \| "words" \| "characters"` | 欄の種類による | iOS、Android、Web |

### `autoComplete`

自動入力で入れてほしい値の種類です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `autoComplete` の一覧は [入力の補助](input-hints.md) | OS に任せる | iOS、Android、Web |

### `autoCorrect`

綴りを自動で直すかを指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | 欄の種類による | iOS、Android、Web |

### `autoFocus`

表示したときにフォーカスを移します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `caretHidden`

キャレットを描きません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `clearTextOnFocus`

フォーカスしたときに文字を消し、`onChange` を呼びます。`readOnly` の欄は消しません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `cursorColor`

キャレットの色です。CSS の `caret-color` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 文字の色 | すべて |

### `defaultValue`

`value` を指定しない欄の、最初の文字です。後から変えても反映しません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `editable`

`false` は `readOnly` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | true | すべて |

### `enterKeyHint`

画面のキーボードの確定キーに出す言葉です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"enter" \| "done" \| "go" \| "next" \| "previous" \| "search" \| "send"` | 通常 | iOS、Android、Web |

### `inputMode`

キーボードの種類です。`type`、`inputMode`、`keyboardType` の順で、最初の指定を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"text" \| "decimal" \| "numeric" \| "tel" \| "search" \| "email" \| "url"` | "text" | iOS、Android、Web |

### `keyboardType`

`inputMode` の React Native の名前です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"default" \| "email-address" \| "numeric" \| "number-pad" \| "decimal-pad" \| "phone-pad" \| "url" \| "web-search"` | "default" | iOS、Android、Web |

### `maxFontSizeMultiplier`

OS の文字サイズの倍率の上限です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `maxLength`

利用者が入力できる長さの上限です。HTML と同じく UTF-16 の単位で数え、絵文字などの途中では切りません。日本語などの変換中は超えることがあり、確定するときに切り詰めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `onChange`

入力が変わるたびに呼びます。新しい値は `event.value` です。以前の名前 `onInput` も使えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: InputEvent) => void` | なし | すべて |

### `onChangeText`

入力が変わるたびに、新しい文字を渡して呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(text: string) => void` | なし | すべて |

### `onEndEditing`

フォーカスを失って入力を終えたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: InputEvent) => void` | なし | すべて |

### `onKeyPress`

`onKeyDown` の React Native の名前です。押したキーは `event.key` です。両方を指定すると `onKeyDown` だけを呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: KeyEvent) => void` | なし | すべて |

### `onSelectionChange`

選択範囲かキャレットが変わったときに呼びます。位置は UTF-16 の単位です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: SelectionEvent) => void` | なし | すべて |

### `onSubmitEditing`

確定キーを押したときに呼びます。複数行の欄では `submitBehavior` が `submit` か `blurAndSubmit` のときだけ呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: InputEvent) => void` | なし | すべて |

### `placeholder`

入力前に薄く表示する文字です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `placeholderTextColor`

`placeholder` の色です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 文字の色を薄くした色 | すべて |

### `readOnly`

利用者が文字を変えられなくします。選択とコピーはできます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `returnKeyType`

`enterKeyHint` の React Native の名前です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"default" \| "done" \| "go" \| "next" \| "previous" \| "search" \| "send"` | "default" | iOS、Android、Web |

### `secureTextEntry`

文字を隠します。`type="password"` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `selection`

選択範囲です。`value` と一緒に指定します。`end` を省くとキャレットの位置になります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ start: number; end?: number }` | なし | すべて |

### `selectionColor`

選んだ範囲の背景の色です。透ける色を指定してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 半透明の青 | すべて |

### `selectTextOnFocus`

フォーカスしたときに全体を選びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `submitBehavior`

確定キーでの動きです。`blurAndSubmit` は送信の後にフォーカスを外し、`newline` は改行だけを入れます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"submit" \| "blurAndSubmit" \| "newline"` | 1行は "submit"、複数行は "newline" | すべて |

### `textContentType`

`autoComplete` の React Native の名前です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"username" \| "password" \| "newPassword" \| "oneTimeCode" \| "emailAddress" など` | OS に任せる | iOS、Android、Web |

### `type`

欄の種類です。`TextArea` にはありません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"text" \| "password" \| "number" \| "email" \| "url" \| "tel" \| "search"` | "text" | すべて |

### `value`

表示する文字です。`onChange` で書き戻すと、画面と状態が揃います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## ref の操作

### `focus()`

欄にフォーカスを移します。

### `blur()`

欄のフォーカスを外します。

## React Native との違い

- `onChange` の値は `event.value` です。`onSubmitEditing` と `onEndEditing` も同じです。
- 1 行の欄の `submitBehavior` は、省略すると `submit` です(React Native は `blurAndSubmit`)。
- `multiline` はありません。`TextArea` を使います。
- `clearButtonMode`、`contextMenuHidden`、`showSoftInputOnFocus`、`spellCheck`、`scrollEnabled`、`onContentSizeChange`、`keyboardAppearance`、`enablesReturnKeyAutomatically`、`inputAccessoryViewID`、`selectionHandleColor`、`returnKeyLabel` はまだありません。
- `underlineColorAndroid`、`disableFullscreenUI`、`inlineImageLeft`、`importantForAutofill`、`passwordRules`、`lineBreakStrategyIOS` は、OS の入力欄の部品に固有の指定なので足していません。Ruvo の欄は自分で描きます。
- `textAlign` は CSS の `text-align` を使います。

## 関連

- [入力の補助](input-hints.md)
- [フォーム](forms.md)

## 対応状況

対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。
