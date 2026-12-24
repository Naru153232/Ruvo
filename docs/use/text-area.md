# TextArea

複数行の入力欄です。`value` と `onChange` の使い方は `Input` と同じで、改行は `\n` です。

```tsx
import { TextArea, state } from "velix";

const memo = state("");

<TextArea
	value={memo.value}
	rows={4}
	placeholder="メモ"
	onChange={(event) => (memo.value = event.value)}
/>;
```

- `rows` は初めの高さの行数です。省略すると 2 です。
- `placeholder`、`disabled`、`aria-label` を指定できます。`type` はありません。
- 中身がはみ出すと欄の中でスクロールし、`onScroll` が届きます。

## 入力の制限と最初のフォーカス

- `autoFocus` は、表示したときにフォーカスを移します。
- `readOnly` は、利用者が文字を変えられなくします。選択とコピーはできます。画面のキーボードは出ることがあります。
- `maxLength` は、利用者が入力できる長さの上限です。HTML と同じく UTF-16 の単位で数え、絵文字などの途中では切りません。日本語などの変換中は超えることがあり、確定するときに切り詰めます。アプリが `value` に入れた長い文字は切り詰めません。
