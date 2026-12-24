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

- 開いている間は、Tab の移動と読み上げを一番手前の面の中に限り、後ろのフォーカスを外します。閉じると元に戻します。自動で読み上げる知らせ（toast など）は、後ろにあっても読みます。
- `aria-label` を指定すると、支援技術にダイアログの名前と役割を伝えます。指定がなければ、中の要素だけを読みます。
- 開閉の動きはありません。
