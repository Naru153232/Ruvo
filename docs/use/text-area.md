# TextArea

複数行の入力欄です。改行は `\n` です。

```tsx
import { TextArea, state } from "ruvo";

const memo = state("");

<TextArea
	value={memo.value}
	rows={4}
	placeholder="メモ"
	onChangeText={(text) => (memo.value = text)}
/>;
```

[Input の props](input.md) を `type` のほかすべて使えます。中身がはみ出すと欄の中でスクロールし、`onScroll` が届きます。

## Props

### `numberOfLines`

`rows` の React Native の名前です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | 2 | すべて |

### `rows`

初めの高さの行数です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | 2 | すべて |

## React Native との違い

- `submitBehavior` を省略すると、確定キーは改行を入れます。
- ほかは [Input](input.md) の「React Native との違い」と同じです。
