# Select、DatePicker、TimePicker

選んだ値はアプリが持ちます。`DatePicker` の値は `YYYY-MM-DD`、`TimePicker` は `HH:MM` です。

```tsx
import { DatePicker, Select, TimePicker, state } from "ruvo";

const color = state("red");
const day = state("2026-01-01");
const time = state("09:00");

<Select
	aria-label="色"
	options={[
		{ value: "red", label: "赤" },
		{ value: "blue", label: "青" },
	]}
	value={color.value}
	onChange={(next) => (color.value = next)}
/>;
<DatePicker value={day.value} minimumDate="2026-01-01" onChange={(next) => (day.value = next)} />;
<TimePicker value={time.value} minuteStep={5} onChange={(next) => (time.value = next)} />;
```

[View の props](view-text-button.md) も使えます。

## Props

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `itemStyle`

`Select` だけ。一覧の行すべてに足すスタイル。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Style` | なし | すべて |

### `maximumDate`

`DatePicker` だけ。選べる最後の日。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| Date` | なし | すべて |

### `maxYear`

`DatePicker` だけ。年の候補の最後。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `今年の10年後` | すべて |

### `minimumDate`

`DatePicker` だけ。選べる最初の日。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| Date` | なし | すべて |

### `minuteInterval`

`TimePicker` だけ。`minuteStep` と同じ。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `minuteStep`

`TimePicker` だけ。分の候補の間隔。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `minYear`

`DatePicker` だけ。年の候補の最初。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `今年の100年前` | すべて |

### `onChange`

選ぶと呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `onClose`

`Select` だけ。一覧を閉じたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onOpen`

`Select` だけ。一覧を開いたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onValueChange`

`onChange` と同じ。両方を指定すると両方を呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `options`

`Select` だけ。候補。`disabled` の行は選べません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ value: string; label: string; disabled?: boolean }[]` | なし | すべて |

### `placeholder`

`Select` だけ。値がないときの文字。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `value`

今の値。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## 動き

- `Select` は、押した位置の近くに一覧を重ねて開きます。候補を選ぶか、外側を押すか、Escape や戻る操作で閉じ、フォーカスを開くボタンに戻します。候補の間は Tab で移ります(矢印キーは未対応)。
- `DatePicker` は、月の日数を超える日を末日にし、`minimumDate` と `maximumDate` の外は期間の端にします。
- 各 OS の標準の選択画面は使いません。

## React Native との違い

`Picker` や `DateTimePicker` の `mode`、`display`、`is24Hour`、`locale`、`prompt`、`dropdownIconColor` はありません。どの OS でも同じ一覧を Ruvo が描くためです。
