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

- `Select` は、押した位置の近くに一覧を重ねて開きます。候補を選ぶか、外側を押すか、Escape や戻る操作で閉じ、フォーカスを開くボタンに戻します。候補の間は Tab で移ります（矢印キーは未対応）。
- `DatePicker` の値は `YYYY-MM-DD` です。月の日数を超える日は末日にします。年の範囲は `minYear` と `maxYear` で指定します。
- `TimePicker` の値は `HH:MM` です。
- 各 OS の標準の選択画面は使いません。
