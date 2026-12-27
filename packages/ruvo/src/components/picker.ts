// 仕様書12章の、候補から選ぶ部品。選んだ値はアプリが持ち、一覧の開閉だけを部品が持つ。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { useViewport } from "ruvo/app";
import { place } from "ruvo/context-menu";
import { jsx } from "ruvo/jsx-runtime";
import type {
	Child,
	ClickEvent,
	Component,
	ElementProps,
	KeyEvent,
	Style,
	VNode,
} from "ruvo/jsx-runtime";
import { styleText } from "ruvo/props";
import { useState } from "ruvo/state";

type ViewProps = ElementProps["view"];

export type Option = { value: string; label: string; disabled?: boolean };

export type SelectProps = ViewProps & {
	options: readonly Option[];
	value?: string;
	onChange?: (value: string) => void;
	/** `onChange` と同じ。React Native の名前。 */
	onValueChange?: (value: string) => void;
	/** 値がないときに表示する文字。 */
	placeholder?: string;
	/** 一覧を開いたときと閉じたときに呼ぶ。 */
	onOpen?: () => void;
	onClose?: () => void;
	/** 一覧の行すべてに足すスタイル。 */
	itemStyle?: Style;
};

export type TabsProps = ViewProps & {
	items: readonly Option[];
	value: string;
	onChange?: (value: string) => void;
	/** `onChange` と同じ。 */
	onValueChange?: (value: string) => void;
	/** 見出しすべてに足すスタイル。 */
	tabStyle?: Style;
	/** 選んでいる見出しに、`tabStyle` の後で足すスタイル。 */
	activeTabStyle?: Style;
};

export type TimePickerProps = ViewProps & {
	/** `HH:MM`。 */
	value?: string;
	onChange?: (value: string) => void;
	/** `onChange` と同じ。 */
	onValueChange?: (value: string) => void;
	/** 分の候補の間隔。 */
	minuteStep?: number;
	/** `minuteStep` と同じ。両方あれば `minuteStep` を使う。 */
	minuteInterval?: number;
};

export type DatePickerProps = ViewProps & {
	/** `YYYY-MM-DD`。 */
	value?: string;
	onChange?: (value: string) => void;
	/** `onChange` と同じ。 */
	onValueChange?: (value: string) => void;
	minYear?: number;
	maxYear?: number;
	/** 選べる最初と最後の日。`YYYY-MM-DD` か `Date`(端末の地域の日付)。 */
	minimumDate?: string | Date;
	maximumDate?: string | Date;
};

/** 既定のクラスをアプリのクラスの前に付けて View を作る。 */
function view(name: string, props: ViewProps): VNode {
	const { class: given, className, ...rest } = props;
	const names = [name, className ?? given].filter(Boolean).join(" ");

	return jsx("view", { ...rest, class: names });
}

/** 押すと一覧を画面に重ねて開き、1つを選ぶ。 */
export const Select: Component<SelectProps> = (props) => {
	const {
		options,
		value,
		onChange,
		onValueChange,
		onOpen,
		onClose,
		itemStyle,
		placeholder,
		disabled,
		...rest
	} = props;
	// 一覧を開いた場所。閉じている間は `null`。
	const [at, setAt] = useState<{ x: number; y: number } | null>(null);
	const { width, height } = useViewport();
	const open = at !== null;
	const close = () => {
		setAt(null);
		onClose?.();
	};
	const selected = options.find((option) => option.value === value);

	const trigger = jsx("button", {
		class: "ruvo-select-trigger",
		"aria-label": props["aria-label"],
		// `aria-label` があると表示の文字は読まれないので、選んだ値を別に伝える。
		"aria-valuetext": selected?.label,
		"aria-expanded": open,
		disabled,
		onPress: (event: ClickEvent) => {
			if (open) {
				close();
				return;
			}

			setAt({ x: event.x, y: event.y });
			onOpen?.();
		},
		children: selected?.label ?? placeholder ?? "",
	});

	/** 候補の1行。 */
	const row = (option: Option): VNode =>
		jsx(
			"button",
			{
				class: option.value === value ? "ruvo-select-option ruvo-checked" : "ruvo-select-option",
				"aria-selected": option.value === value,
				disabled: option.disabled,
				style: itemStyle,
				onPress: (event: ClickEvent) => {
					event.stopPropagation();
					close();
					onChange?.(option.value);
					onValueChange?.(option.value);
				},
				children: option.label,
			},
			option.value,
		);

	const list = at && !disabled
		? jsx("view", {
			class: "ruvo-overlay ruvo-menu-overlay",
			// Escape と OS の戻る操作で閉じ、フォーカスと読み上げは一覧の中に限る。
			ruvoBack: true,
			"data-ruvo-modal": true,
			onPress: (event: ClickEvent) => {
				event.stopPropagation();
				close();
			},
			onKeyDown: (event: KeyEvent) => {
				if (event.key === "Escape" || event.key === "GoBack") {
					event.preventDefault();
					event.stopPropagation();
					close();
				}
			},
			children: jsx("view", {
				class: "ruvo-panel ruvo-menu-panel ruvo-select-list",
				style: place(at, width, height),
				onPress: (event: ClickEvent) => event.stopPropagation(),
				children: options.map(row),
			}),
		})
		: null;

	// 候補を選ぶと一覧が消えるので、フォーカスを開くボタンへ戻してもらう。
	const scope: Record<string, unknown> = { ruvoFocusScope: true };

	return view("ruvo-select", { ...rest, ...scope, children: [trigger, list] });
};

/** 見出しを押して、表示する内容を切り替える。子には選んでいる内容を渡す。 */
export const Tabs: Component<TabsProps> = (props) => {
	const {
		items,
		value,
		onChange,
		onValueChange,
		tabStyle,
		activeTabStyle,
		children,
		...rest
	} = props;

	/** 見出しの1つ。 */
	const tab = (item: Option): VNode =>
		jsx(
			"button",
			{
				class: item.value === value ? "ruvo-tab ruvo-checked" : "ruvo-tab",
				role: "tab",
				"aria-selected": item.value === value,
				disabled: item.disabled,
				style: item.value === value && activeTabStyle !== undefined
					? [styleText(tabStyle), styleText(activeTabStyle)].filter(Boolean).join("; ")
					: tabStyle,
				onPress: () => {
					onChange?.(item.value);
					onValueChange?.(item.value);
				},
				children: item.label,
			},
			item.value,
		);

	const list = view("ruvo-tab-list", { role: "tablist", children: items.map(tab) });
	const panel = view("ruvo-tab-panel", { children });

	return view("ruvo-tabs", { ...rest, children: [list, panel] });
};

/** `from` から `to` までの整数を、桁をそろえた候補にする。 */
function numbers(from: number, to: number, width: number, step = 1): Option[] {
	const options: Option[] = [];

	for (let number = from; number <= to; number += step) {
		const text = String(number).padStart(width, "0");

		options.push({ value: text, label: text });
	}

	return options;
}

/** 今の値が候補になければ、数の順の位置に加える。数でない値は加えない。 */
function including(options: Option[], value: string | undefined): Option[] {
	if (value === undefined || !/^\d+$/.test(value) || options.some((option) => option.value === value)) {
		return options;
	}

	const after = options.findIndex((option) => Number(option.value) > Number(value));
	const at = after < 0 ? options.length : after;

	return [...options.slice(0, at), { value, label: value }, ...options.slice(at)];
}

/** 名前と読み上げる名前をそろえた、数の選択欄を作る。 */
function part(
	name: string,
	options: Option[],
	value: string | undefined,
	disabled: boolean | undefined,
	onChange: (value: string) => void,
): Child {
	const props = { options, value, disabled, onChange, placeholder: name, "aria-label": name };

	return jsx(Select, props, name);
}

/** 時と分を選ぶ。 */
export const TimePicker: Component<TimePickerProps> = (props) => {
	const {
		value,
		onChange,
		onValueChange,
		minuteInterval,
		minuteStep = minuteInterval ?? 1,
		disabled,
		...rest
	} = props;
	const change = (next: string) => {
		onChange?.(next);
		onValueChange?.(next);
	};
	const [hour, minute] = value?.split(":") ?? [];
	const step = Number.isInteger(minuteStep) && minuteStep > 0 ? minuteStep : 1;
	const children = [
		part("HH", numbers(0, 23, 2), hour, disabled, (next) => {
			change(`${next}:${minute ?? "00"}`);
		}),
		part("mm", including(numbers(0, 59, 2, step), minute), minute, disabled, (next) => {
			change(`${hour ?? "00"}:${next}`);
		}),
	];

	return view("ruvo-picker", { ...rest, children });
};

/** 年と月の日数に収まる `YYYY-MM-DD` を作る。 */
function date(year: string, month: string, day: string): string {
	const last = new Date(Date.UTC(Number(year), Number(month), 0)).getUTCDate();
	const clamped = String(Math.min(Number(day), last)).padStart(2, "0");

	return `${year}-${month}-${clamped}`;
}

/** `Date` は端末の地域の日付にする。 */
function dayText(value: string | Date | undefined): string | undefined {
	if (!(value instanceof Date)) {
		return value;
	}

	const two = (number: number) => String(number).padStart(2, "0");

	return `${value.getFullYear()}-${two(value.getMonth() + 1)}-${two(value.getDate())}`;
}

/** 年、月、日を選ぶ。 */
export const DatePicker: Component<DatePickerProps> = (props) => {
	const {
		value,
		onChange,
		onValueChange,
		minYear,
		maxYear,
		minimumDate,
		maximumDate,
		disabled,
		...rest
	} = props;
	const lowest = dayText(minimumDate);
	const highest = dayText(maximumDate);
	const [year, month, day] = value?.split("-") ?? [];
	const current = new Date().getFullYear();
	const lowestYear = lowest === undefined ? undefined : Number(lowest.slice(0, 4));
	const highestYear = highest === undefined ? undefined : Number(highest.slice(0, 4));
	const first = Math.max(minYear ?? lowestYear ?? current - 100, lowestYear ?? -Infinity);
	const last = Math.min(maxYear ?? highestYear ?? current + 10, highestYear ?? Infinity);
	const fallback = String(Math.min(Math.max(current, first), last));
	const days = new Date(Date.UTC(Number(year ?? fallback), Number(month ?? "01"), 0));
	/** 選べる期間に収めて知らせる。`YYYY-MM-DD` は文字の順が日付の順になる。 */
	const change = (next: string) => {
		const early = lowest !== undefined && next < lowest ? lowest : next;
		const inside = highest !== undefined && early > highest ? highest : early;

		onChange?.(inside);
		onValueChange?.(inside);
	};
	const children = [
		part("YYYY", including(numbers(first, last, 4), year), year, disabled, (next) => {
			change(date(next, month ?? "01", day ?? "01"));
		}),
		part("MM", numbers(1, 12, 2), month, disabled, (next) => {
			change(date(year ?? fallback, next, day ?? "01"));
		}),
		part("DD", numbers(1, days.getUTCDate(), 2), day, disabled, (next) => {
			change(date(year ?? fallback, month ?? "01", next));
		}),
	];

	return view("ruvo-picker", { ...rest, children });
};
