# Checkbox、Radio、Switch

状態はアプリが持ち、部品は `checked` を表示して、押されると `onChange(次の値)` を呼びます。子は印の右に置きます。

```tsx
import { Checkbox, Text, state } from "velix";

const agreed = state(false);

<Checkbox checked={agreed.value} onChange={(next) => (agreed.value = next)}>
	<Text>同意する</Text>
</Checkbox>;
```

- `Radio` は、選択中に押しても通知しません。いくつかの中から1つを選ぶ管理はアプリで行います。
- `disabled` で操作を止めます。
- 役割と状態は支援技術へ伝わり、Tab で移動して Enter と空白キーで押せます。
- 選択中は CSS の `:checked` と `.velix-checked` に一致します。
