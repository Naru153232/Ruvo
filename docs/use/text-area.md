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
