# Checkbox、Radio、Switch

状態はアプリが持ち、部品は表示して、押されると次の値を知らせます。子は印の右に置きます。

```tsx
import { Checkbox, Switch, Text, state } from "ruvo";

const agreed = state(false);

<Checkbox checked={agreed.value} onChange={(next) => (agreed.value = next)}>
	<Text>同意する</Text>
</Checkbox>;
<Switch value={agreed.value} onValueChange={(next) => (agreed.value = next)} trackColor={{ true: "#16a34a" }} />;
```

[View の props](view.md) も使えます。

## Props

### `checked`

選んでいるか。`value` とどちらかが必要です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

### `color`

選んでいるときの印(`Switch` は帯)の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `native`

`false` で、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onChange`

利用者が押したときに、次の状態を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(checked: boolean) => void` | なし | すべて |

### `onValueChange`

`onChange` と同じ。両方を指定すると両方を呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(checked: boolean) => void` | なし | すべて |

### `thumbColor`

`Switch` だけ。つまみの色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `trackColor`

`Switch` だけ。切と入の帯の色。`true` は `color` より優先します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ false?: string; true?: string }` | なし | すべて |

### `value`

`checked` と同じ。両方あれば `checked` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

## OS の部品

| 部品 | iOS | macOS | Android | Windows | Linux、Web |
|---|---|---|---|---|---|
| `Switch` | `UISwitch` | `NSSwitch` | `Switch` | Ruvo が描く | Ruvo が描く |
| `Checkbox`、`Radio` | Ruvo が描く(標準の部品がない) | `NSButton` | `CheckBox`、`RadioButton` | `Button` | Ruvo が描く |

色を指定して OS の部品がその色に対応しないときと、`native={false}` のときは、Ruvo が描きます。OS の部品には CSS の色や影が効きません。CSS で見た目を作るときは `native={false}` を指定します。実機では未確認です。

## 動き

- `Radio` は、選択中に押しても知らせません。いくつかの中から1つを選ぶ管理はアプリで行います。
- 役割と状態は支援技術へ伝わり、Tab で移動して Enter と空白キーで押せます。
- 選択中は CSS の `:checked` と `.ruvo-checked` に一致します。

## React Native との違い

- `onChange` はイベントではなく次の値を受け取ります。
- `ios_backgroundColor` はありません。どの OS でも同じ形を描くので、`trackColor.false` を使います。
- OS の標準のスイッチではなく、Ruvo が描きます。
