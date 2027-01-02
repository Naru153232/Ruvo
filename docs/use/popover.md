# Popover と Tooltip

`Popover` は要素のそばに好きな中身の面を、`Tooltip` は短い説明を出します。

```tsx
import { Button, Popover, Text, Tooltip, View, state } from "ruvo";

const open = state(false);

export default function App() {
	return (
		<View>
			<Popover
				visible={open.value}
				onClose={() => (open.value = false)}
				content={<Text>並べ替えの条件</Text>}
			>
				<Button onPress={() => (open.value = true)}>並べ替え</Button>
			</Popover>
			<Tooltip label="一覧に加える">
				<Button aria-label="加える">＋</Button>
			</Tooltip>
		</View>
	);
}
```

iOS では `Popover` の背景にガラスを使い、指す要素へしっぽを向けた吹き出しになります。ガラスを使わない面にするときは `glass={false}` を指定します。
通常の面は、暗い配色では暗い背景と明るい文字になります。CSS で指定した色が優先します。[View の props](view.md) も使えます。

## Props

### `nativeWheels`

iOS では、数値を回して選ぶ吹き出しを標準のピッカーで表示できます。1〜8 列を横に並べ、各列は連続する整数を最大 10,000 行まで扱います。表示する行の文字だけを OS の要求に応じて作ります。

```tsx
<Popover
	visible={open}
	placement="bottom"
	onClose={() => setOpen(false)}
	nativeWheels={{
		width: 280, rowHeight: 40, padding: 12,
		columns: [
			{ min: 1, max: 100, value: count, suffix: "個" },
			{ min: 1, max: 10, value: sets, suffix: "組" },
		],
		onCommit: ([n, s]) => { setCount(n); setSets(s); },
	}}
	content={<QuantityForm />}
>
	<Button onPress={() => setOpen(true)}>数量</Button>
</Popover>
```

- `value` は `min` 以上 `max` 以下です。各値は符号付き 32 ビット整数です。`prefix` と `suffix` はそれぞれ UTF-8 で最大 128 バイトです。
- 寸法は整数で、幅は 80〜1024、行の高さは 20〜100、余白は 0〜64 です。左右の余白の合計は幅未満にします。既定値は例のとおりで、3 行分と上下の余白を合わせた高さを OS に伝えます。
- 開いたときの値を保ち、外側を押して閉じると変更がある場合だけ `onCommit`、続けて `onClose` と `onDismiss` を呼びます。親が閉じた場合や部品が外れた場合は確定しません。
- 背面は見えたまま操作が止まります。面の外観は OS に任せ、`placement` と `arrow` で向きと矢印を指定します。
- 対応していないホストでは `content` を表示します。上の `QuantityForm` はアプリが用意する部品です。選択肢の配列をこの部品内で作ると、iOS で配列を作る処理も省けます。

### `onDismiss`

`Popover` だけ。閉じる動きが終わって、面が消えたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `arrow`

`Popover` だけ。指す要素へ向くしっぽ(矢印)を出します。面が出た側に合わせて上下左右のどれかを向き、画面の端で面が反転したりずれたりしても指す要素を向きます。

色を変えた面では、しっぽの色も合わせます。通常の面は `.ruvo-popover-arrow` の `color`、ガラスの面は `.ruvo-popover-arrow` の `background-color` です。向きごとに指定するときは `.ruvo-tip-top`、`.ruvo-tip-bottom`、`.ruvo-tip-left`、`.ruvo-tip-right` を使います。名前は面が指す要素のどちら側に出たかを表します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `content`

`Popover` だけ。面の中身。子は、面が指す要素です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `delay`

`Tooltip` だけ。マウスを重ねるか長押ししてから出すまでの時間(ミリ秒)。`onLongPress` を指定したときの長押しは、OS の標準の時間です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `300` | すべて |

### `glass`

`Popover` だけ。面を [GlassView](glass-view.md) と同じガラスにします。`true` と `"regular"` は標準のガラス、`"clear"` は背景がより透けるガラスです。`false` で通常の面に戻ります。

iOS 26 以降では、面の背景に OS の Liquid Glass を使います。OS のガラスが使えない場合は Ruvo が背景をぼかします。しっぽは小さいので、どの OS でも Ruvo がぼかして描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean \| "regular" \| "clear"` | iOS は `true`、ほかは `false` | すべて |

### `label`

`Tooltip` だけ。説明の文字。読み上げにも、要素の説明として伝えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `onClose`

`Popover` だけ。外側を押すか、Escape か戻る操作をすると呼びます。閉じるのはアプリが行います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `placement`

出す側。省略すると、画面の広いほうの上か下です。`left` と `right` は `Popover` だけです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"top" \| "bottom" \| "left" \| "right"` | なし | すべて |

### `visible`

`Popover` だけ。`true` の間だけ表示します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

## 動き

- `Tooltip` は、マウスを重ねるか、指で長押しすると出ます。
- `Popover` の中身と `Tooltip` は、どの OS でも Ruvo が描きます。
