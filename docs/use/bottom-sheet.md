# BottomSheet

画面の下から出る面です。指で引いて高さを変えるか、下へ引いて閉じます。開閉の状態はアプリが持ちます。

```tsx
import { BottomSheet, Button, Text, View, state } from "ruvo";

const open = state(false);

export default function App() {
	return (
		<View>
			<Button onPress={() => (open.value = true)}>絞り込む</Button>
			<BottomSheet
				visible={open.value}
				detents={["auto", "full"]}
				onClose={() => (open.value = false)}
			>
				<Text>条件を選ぶ</Text>
			</BottomSheet>
		</View>
	);
}
```

[View の props](view.md) も使えます。

## iOS で親の上にもう一枚開く

iOS 16 以降では、親の `visible` を `true` に保ち、親を開いた後の操作で子を開きます。親の後に子を置き、両方とも標準のシートと背景を使います。子の `onClose` では子だけを閉じます。

```tsx
import { BottomSheet, Button, Input, View, state } from "ruvo";

const editing = state(false);
const choosing = state(false);

/** 名前を編集している途中で別の設定を開く。 */
export default function Editor() {
	return (
		<View>
			<Button onPress={() => (editing.value = true)}>編集</Button>
			<BottomSheet visible={editing.value} onClose={() => (editing.value = false)}>
				<Input placeholder="名前" />
				<Button onPress={() => (choosing.value = true)}>設定を開く</Button>
			</BottomSheet>
			<BottomSheet visible={choosing.value} onClose={() => (choosing.value = false)}>
				<Button onPress={() => (choosing.value = false)}>戻る</Button>
			</BottomSheet>
		</View>
	);
}
```

子を開いている間、親は開く直前の静止表示になり、操作と読み上げは子に限られます。親の要素を取り除いたり `key` を変えたりしなければ、入力値やスクロール位置を保持できます。子を開く直前のフォーカス先が親に残っていて操作可能な場合は、そこへ戻します。

## Props

### `onShow` `onDismiss`

`onShow` は表示したとき、`onDismiss` は閉じる動きが終わって消えたときに呼びます。閉じる操作がされた時点は `onClose` で分かります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `backdrop`

`false` で背景を暗くせず、後ろの画面も操作できます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `detents`

止まる高さの一覧。`"auto"` は中身の高さ、`"half"` は画面の半分、`"full"` は画面いっぱい、1 以下の数は画面に対する割合、大きい数は px です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `("auto" \| "half" \| "full" \| number)[]` | `["auto"]` | すべて |

### `dismissible`

`false` で、引いても背景を押しても閉じません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `handle`

上端のつまみを出すか。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `initialDetent`

開いたときの高さの番号。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | すべて |

### `onClose`

下へ引く、背景を押す、Escape か戻る操作をすると呼びます。閉じるのはアプリが行います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onDetentChange`

止まる高さが変わると、`detents` の番号を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(index: number) => void` | なし | すべて |

### `visible`

`true` の間だけ表示します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

## 動き

- 中身が長いと、面の中でスクロールします。いちばん上までスクロールした中身を下へ引くと、面が下がります。
- iOS 16 以降は OS の標準のシート (`UISheetPresentationController`) で出します。出し入れ、引く操作、つまみは OS が受け持ちます。`native={false}` か `backdrop={false}` では、ほかの OS と同じく Ruvo が描き、離した速さも見て近い高さに止めます。OS のシートを開いている間、後ろの画面は開く前の見た目のままで、`Toast` のようにシートの外へ出す表示は見えません。`onClose` では `visible` を `false` にしてください。
- 引く操作のいらない面は [Sheet](overlays.md)、操作を選ぶだけの一覧は [ActionSheet](feedback.md) を使います。
