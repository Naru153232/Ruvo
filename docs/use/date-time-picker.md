# DateTimePicker と MultiDatePicker

`DateTimePicker` は日付と時刻 (`YYYY-MM-DDTHH:MM`) を、`MultiDatePicker` は何日でも選びます。日付か時刻だけなら [DatePicker と TimePicker](select.md) を使います。

```tsx
import { DateTimePicker, MultiDatePicker, View, state } from "ruvo";

const start = state("2026-04-01T09:00");
const holidays = state<string[]>([]);

export default function App() {
	return (
		<View>
			<DateTimePicker value={start.value} onChange={(next) => (start.value = next)} />
			<MultiDatePicker value={holidays.value} onChange={(next) => (holidays.value = next)} />
		</View>
	);
}
```

[View の props](view.md) も使えます。

## Props

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `display`

`DateTimePicker` だけ。`compact` は押すと開く欄、`graphical` は暦、`wheel` は回す一覧、`field` は OS の入力欄。省略した場合と、`field` で対応する入力欄がない場合は、日付の欄と時刻の欄を並べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"compact" \| "graphical" \| "wheel" \| "field"` | なし | すべて |

### `maximumDate`

選べる最後。`Date` は端末の地域の日時にします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| Date` | なし | すべて |

### `minimumDate`

選べる最初。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| Date` | なし | すべて |

### `minuteStep`

`DateTimePicker` だけ。分の候補の間隔。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `native`

`false` にすると、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onChange`

`DateTimePicker` は文字、`MultiDatePicker` は古い日から並べた配列を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value) => void` | なし | すべて |

### `value`

`DateTimePicker` は `YYYY-MM-DDTHH:MM`、`MultiDatePicker` は `YYYY-MM-DD` の配列。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| string[]` | なし | すべて |

## 動き

- iOS で `DateTimePicker` の `display` を省略すると、欄を押して日付は標準の暦、時刻は標準の輪で選びます。`styles` や `classNames` で `trigger` と `band` の一方か両方だけを指定しても同じです。`band` は Ruvo の輪を表示したときに使います。手動の一覧を開くには `native={false}` を指定します。
- `compact` の面は、開いている間に無効にすると閉じます。
- OS の部品があるホストではそれを重ね、なければ Ruvo が描きます。`native={false}` のときと、ほかの要素に隠れる間も Ruvo が描きます。CSS で見た目を作るときは `native={false}` を指定します。
- 暦は前の月と次の月のボタンを持ちます。曜日と月の名前は `Intl` で書き、`Intl` のない環境では数字にします。週の始まりは言語と地域に合わせます。
- 暦では、矢印で 1 日と 1 週間、Home と End で週の端、PageUp と PageDown で月 (Shift を足すと年) を移り、Enter で選びます。
