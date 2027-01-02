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

[View の props](view.md) も使えます。

## Props

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `display`

`Select` は `"menu"` で OS の選択欄を使います (`itemStyle` か使えない行があるときは使いません)。`DatePicker` と `TimePicker` は、`compact` (押すと開く欄)、`graphical` (暦。時刻は回す一覧)、`wheel` (回す一覧)、`field` (OS の入力欄) を指定できます。OS の部品がなければ Ruvo が描きます。省略すると、これまでと同じ欄です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"menu" / "compact" \| "graphical" \| "wheel" \| "field"` | なし | すべて |

### `itemStyle`

`Select` だけ。一覧の行すべてに足すスタイル。指定すると、OS のメニューではなく Ruvo が描きます。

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

### `native`

`false` で、OS の選択画面があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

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

## OS の表示

| 部品 | iOS | macOS | Android | Windows | Linux、Web |
|---|---|---|---|---|---|
| `Select` | `UIMenu`(iOS 17.4 以降) | `NSMenu` | `PopupMenu` | ポップアップ メニュー | Ruvo が描く |
| `DatePicker` | `UIDatePicker` の暦 | `NSDatePicker` の暦 | `DatePickerDialog` | `SysMonthCal32` の暦 | 年、月、日の一覧 |
| `TimePicker` | `UIDatePicker` の回す輪 | `NSDatePicker` | `TimePickerDialog` | `SysDateTimePick32` | 時、分の一覧 |

OS の選択画面では、欄は一つになり、決めるボタンを押すと `onChange` を呼びます。`minuteStep` は iOS と Android で使えます。Android で 1 以外を指定すると、時計の画面ではなく、回して選ぶ画面になります。macOS と Windows で 1 以外を指定すると Ruvo が描きます。実機では未確認です。

## 動き

- iOS で `DatePicker` と `TimePicker` の `display` を省略すると、欄を押して日付は標準の暦、時刻は標準の輪で選びます。`styles` や `classNames` で `trigger` と `band` の一方か両方だけを指定しても同じです。`band` は Ruvo の輪を表示したときに使います。手動の一覧を開くには `native={false}` を指定します。
- 開いている間に無効にすると閉じます。
- Ruvo が描く `Select` は、[ContextMenu](context-menu.md) の `mode="dropdown"` と同じ位置の決め方で、欄の下か上に一覧を重ねて開きます。OS のメニューがある環境では、欄を基準に OS のメニューを開きます。候補を選ぶか、外側を押すか、Escape や戻る操作で閉じ、フォーカスを開くボタンに戻します。候補の間は Tab で移ります(矢印キーは未対応)。
- `DatePicker` は、月の日数を超える日を末日にし、`minimumDate` と `maximumDate` の外は期間の端にします。

## MonthPicker

年と月を回して選びます。値は `YYYY-MM` です。

```tsx
import { MonthPicker, state } from "ruvo";

const month = state("2027-01");

<MonthPicker value={month.value} onChange={(next) => (month.value = next)} />;
<MonthPicker display="wheel" value={month.value} onChange={(next) => (month.value = next)} />;
```

`value`、`onChange`、`onValueChange`、`minYear`、`maxYear`、`disabled`、`native` は `DatePicker` と同じです。`minimumDate` と `maximumDate` は `YYYY-MM`、`YYYY-MM-DD`、`Date` を指定できます。`display` は `"compact"` (押すと回す一覧を開く欄) か `"wheel"` (その場の回す一覧) です。

`display` を省略すると、iOS 17.4 以降は OS の年月の輪を下から出します。ほかの OS は Ruvo の欄を押して回す一覧を開きます。実機では未確認です。

## React Native との違い

`Picker` や `DateTimePicker` の `mode`、`display`、`is24Hour`、`locale`、`prompt`、`dropdownIconColor` はありません。12 時間か 24 時間かと、日付の書き方は端末の設定に合わせます。
