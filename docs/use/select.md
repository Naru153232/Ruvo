# Select、DatePicker、TimePicker

選んだ値はアプリが持ちます。

```tsx
import { DatePicker, Select, TimePicker, state } from "velix";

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
<DatePicker value={day.value} onChange={(next) => (day.value = next)} />;
<TimePicker value={time.value} minuteStep={5} onChange={(next) => (time.value = next)} />;
```

- `Select` は、押すと欄の下に一覧を開きます。候補を選ぶと一覧を閉じ、フォーカスを開くボタンに戻します。
- `DatePicker` の値は `YYYY-MM-DD` です。月の日数を超える日は末日にします。年の範囲は `minYear` と `maxYear` で指定します。
- `TimePicker` の値は `HH:MM` です。
- 各 OS の標準の選択画面は使いません。
