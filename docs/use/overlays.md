# Modal、Dialog、Sheet、Drawer

画面に重ねて表示します。`Modal` は画面全体、`Dialog` は中央、`Sheet` は下、`Drawer` は左か右です。

```tsx
import { Button, Dialog, Text, state } from "ruvo";

const open = state(false);

<Dialog visible={open.value} animationType="fade" onClose={() => (open.value = false)}>
	<Text>削除しますか</Text>
	<Button onPress={() => (open.value = false)}>閉じる</Button>
</Dialog>;
```

[View の props](view.md) も使えます。

## Props

### `animationType`

開閉の動き。`slide` は `Drawer` では横から、ほかは下から出て、閉じるときは同じ側へ戻ります。`"none"` で動きをなくします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"none" \| "fade" \| "slide"` | `Drawer` と `Sheet` は `"slide"`、ほかは `"fade"` | すべて |

### `backdropColor`

背景の色。`Modal` は面の色です。`transparent` より優先します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `closeOnBackdrop`

`false` で、背景を押しても閉じる通知をしません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onClose`

背景を押すか、Escape や戻る操作をすると呼びます。閉じるのはアプリです。複数重ねた場合は、後から開いたものに届きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onDismiss`

閉じる動きが終わって、表示をやめたときに呼びます。画面から取り除いたときも含みます。閉じる操作がされた時点は `onClose` で分かります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onRequestClose`

`onClose` と同じ。両方を指定すると両方を呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onShow`

表示したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `side`

`Drawer` だけ。出る側。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"left" \| "right"` | `"left"` | すべて |

### `transparent`

面と背景を塗らず、後ろの画面を見せます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `visible`

`true` の間だけ表示します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

## 動き

- 渡した View の props と子は、重ねる面に付きます。
- 開いている間は、Tab の移動と読み上げを一番手前の面の中に限り、後ろのフォーカスを外します。閉じると元に戻します。自動で読み上げる知らせ(toast など)は、後ろにあっても読みます。
- 開いている間は、面や背景を指やホイールで動かしても後ろの画面はスクロールせず、この部品を中に持つ `SwipeActions` などの指の操作も始まりません。背景を押した通知も、外側の要素には伝えません。`Popover`、`ContextMenu`、背景のある `BottomSheet` も同じです。
- `aria-label` を指定すると、支援技術にダイアログの名前と役割を伝えます。

## React Native との違い

- `animationType` の既定値は `"none"` ではありません。指で引いて閉じる面には [BottomSheet](bottom-sheet.md) を使います。
- `presentationStyle` はありません。`Sheet` や `Dialog` を使います。
- `supportedOrientations`、`onOrientationChange`、`statusBarTranslucent`、`navigationBarTranslucent`、`hardwareAccelerated`、`allowSwipeDismissal` はありません。画面の向きや帯は OS の設定で決まり、Ruvo の面は画面の中に描きます。
