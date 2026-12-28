# SystemButton と PasteButton

OS の標準の見た目のボタンです。`PasteButton` を使うアプリには、クリップボードの機能が入ります。

```tsx
import { PasteButton, SystemButton, View, state } from "ruvo";

const text = state("");

export default function App() {
	return (
		<View>
			<PasteButton onPaste={(pasted) => (text.value = pasted)} />
			<SystemButton title="消す" variant="bordered" destructive onPress={() => (text.value = "")} />
		</View>
	);
}
```

[View の props](view.md) も使えます。

iOS 16 以降の `PasteButton` は OS のボタンで、文字は端末の言語で入ります。大きさは幅 140、高さ 44 が標準です。これより小さくすると、アイコンと文字が入りきらず、OS が中身を描かないことがあります。

## Props

### `destructive`

`SystemButton` だけ。取り消せない操作として赤にします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `native`

`false` にすると、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onError`

`PasteButton` だけ。読み取りに失敗すると呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(error: DeviceError) => void` | なし | すべて |

### `onPaste`

`PasteButton` だけ。貼り付ける文字を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(text: string) => void` | なし | すべて |

### `onPress`

`SystemButton` だけ。押すと呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `title`

`SystemButton` だけ。ボタンの文字。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `variant`

`SystemButton` だけ。面のない形、薄い面、目立つ面。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"plain" \| "bordered" \| "prominent"` | `"plain"` | すべて |

## 動き

- OS の部品があるホストではそれを重ね、なければ Ruvo が描きます。`native={false}` のときと、ほかの要素に隠れる間も Ruvo が描きます。CSS で見た目を作るときは `native={false}` を指定します。
- OS の貼り付けボタンがないときは、`ruvo/clipboard` の読み取りを押下の中で呼びます。OS やブラウザが許可を尋ねることがあります。読み取れない環境では押せません。
