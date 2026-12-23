# Modal、Dialog、Sheet、Drawer

画面に重ねて表示します。`visible` が `true` の間だけ表示し、閉じる操作があると `onClose` を呼びます。

```tsx
import { Button, Dialog, Text, state } from "velix";

const open = state(false);

<Dialog visible={open.value} onClose={() => (open.value = false)}>
	<Text>削除しますか</Text>
	<Button onPress={() => (open.value = false)}>閉じる</Button>
</Dialog>;
```

| 名前 | 表示する場所 |
|---|---|
| `Modal` | 画面全体 |
| `Dialog` | 中央 |
| `Sheet` | 下 |
| `Drawer` | 左。`side="right"` で右 |

背景を押すか、Escape や戻る操作をすると `onClose` を呼びます。複数重ねた場合は、後から開いたものに届きます。

## 制限

- 後ろの画面の要素は、キーボードの移動と支援技術の一覧に残ります。
- 開閉の動きはありません。
