// 仕様書12章の、候補から選ぶ部品。選んだ値はアプリが持ち、一覧の開閉だけを部品が持つ。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { useViewport } from "velix/app";
import { place } from "velix/context-menu";
import { jsx } from "velix/jsx-runtime";
import type { Child, ClickEvent, Component, ElementProps, KeyEvent, VNode } from "velix/jsx-runtime";
import { useState } from "velix/state";

type ViewProps = ElementProps["view"];

export type Option = { value: string; label: string };

export type SelectProps = ViewProps & {
	options: readonly Option[];
	value?: string;
	onChange?: (value: string) => void;
	/** 値がないときに表示する文字。 */
	placeholder?: string;
};

export type TabsProps = ViewProps & {
	items: readonly Option[];
	value: string;
	onChange?: (value: string) => void;
};

export type TimePickerProps = ViewProps & {
	/** `HH:MM`。 */
	value?: string;
	onChange?: (value: string) => void;
	/** 分の候補の間隔。 */
	minuteStep?: number;
};

export type DatePickerProps = ViewProps & {
	/** `YYYY-MM-DD`。 */
	value?: string;
	onChange?: (value: string) => void;
	minYear?: number;
	maxYear?: number;
};

/** 既定のクラスをアプリのクラスの前に付けて View を作る。 */
function view(name: string, props: ViewProps): VNode {
	const { class: given, className, ...rest } = props;
	const names = [name, className ?? given].filter(Boolean).join(" ");

	return jsx("view", { ...rest, class: names });
}

/** 押すと一覧を画面に重ねて開き、1つを選ぶ。 */
export const Select: Component<SelectProps> = (props) => {
	const { options, value, onChange, placeholder, disabled, ...rest } = props;
	// 一覧を開いた場所。閉じている間は `null`。
	const [at, setAt] = useState<{ x: number; y: number } | null>(null);
	const { width, height } = useViewport();
	const open = at !== null;
	const close = () => setAt(null);
	const selected = options.find((option) => option.value === value);

	const trigger = jsx("button", {
		class: "velix-select-trigger",
		"aria-label": props["aria-label"],
		// `aria-label` があると表示の文字は読まれないので、選んだ値を別に伝える。
		"aria-valuetext": selected?.label,
		"aria-expanded": open,
		disabled,
		onPress: (event: ClickEvent) => setAt(open ? null : { x: event.x, y: event.y }),
		children: selected?.label ?? placeholder ?? "",
	});

	/** 候補の1行。 */
	const row = (option: Option): VNode =>
		jsx(
			"button",
			{
				class: "velix-select-option",
				"aria-selected": option.value === value,
				onPress: (event: ClickEvent) => {
					event.stopPropagation();
					close();
					onChange?.(option.value);
				},
				children: option.label,
			},
			option.value,
		);

	const list = at && !disabled
		? jsx("view", {
			class: "velix-overlay velix-menu-overlay",
			// Escape と OS の戻る操作で閉じ、フォーカスと読み上げは一覧の中に限る。
			velixBack: true,
			"data-velix-modal": true,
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
				class: "velix-panel velix-menu-panel velix-select-list",
				style: place(at, width, height),
				onPress: (event: ClickEvent) => event.stopPropagation(),
				children: options.map(row),
			}),
		})
		: null;

	// 候補を選ぶと一覧が消えるので、フォーカスを開くボタンへ戻してもらう。
	const scope: Record<string, unknown> = { velixFocusScope: true };

	return view("velix-select", { ...rest, ...scope, children: [trigger, list] });
};

/** 見出しを押して、表示する内容を切り替える。子には選んでいる内容を渡す。 */
export const Tabs: Component<TabsProps> = (props) => {
	const { items, value, onChange, children, ...rest } = props;

	/** 見出しの1つ。 */
	const tab = (item: Option): VNode =>
		jsx(
			"button",
			{
				class: item.value === value ? "velix-tab velix-checked" : "velix-tab",
				role: "tab",
				"aria-selected": item.value === value,
				onPress: () => onChange?.(item.value),
				children: item.label,
			},
			item.value,
		);

	const list = view("velix-tab-list", { role: "tablist", children: items.map(tab) });
	const panel = view("velix-tab-panel", { children });

	return view("velix-tabs", { ...rest, children: [list, panel] });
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
	const { value, onChange, minuteStep = 1, disabled, ...rest } = props;
	const [hour, minute] = value?.split(":") ?? [];
	const step = Number.isInteger(minuteStep) && minuteStep > 0 ? minuteStep : 1;
	const children = [
		part("HH", numbers(0, 23, 2), hour, disabled, (next) => {
			onChange?.(`${next}:${minute ?? "00"}`);
		}),
		part("mm", including(numbers(0, 59, 2, step), minute), minute, disabled, (next) => {
			onChange?.(`${hour ?? "00"}:${next}`);
		}),
	];

	return view("velix-picker", { ...rest, children });
};

/** 年と月の日数に収まる `YYYY-MM-DD` を作る。 */
function date(year: string, month: string, day: string): string {
	const last = new Date(Date.UTC(Number(year), Number(month), 0)).getUTCDate();
	const clamped = String(Math.min(Number(day), last)).padStart(2, "0");

	return `${year}-${month}-${clamped}`;
}

/** 年、月、日を選ぶ。 */
export const DatePicker: Component<DatePickerProps> = (props) => {
	const { value, onChange, minYear, maxYear, disabled, ...rest } = props;
	const [year, month, day] = value?.split("-") ?? [];
	const current = new Date().getFullYear();
	const first = minYear ?? current - 100;
	const last = maxYear ?? current + 10;
	const fallback = String(Math.min(Math.max(current, first), last));
	const days = new Date(Date.UTC(Number(year ?? fallback), Number(month ?? "01"), 0));
	const children = [
		part("YYYY", including(numbers(first, last, 4), year), year, disabled, (next) => {
			onChange?.(date(next, month ?? "01", day ?? "01"));
		}),
		part("MM", numbers(1, 12, 2), month, disabled, (next) => {
			onChange?.(date(year ?? fallback, next, day ?? "01"));
		}),
		part("DD", numbers(1, days.getUTCDate(), 2), day, disabled, (next) => {
			onChange?.(date(year ?? fallback, month ?? "01", next));
		}),
	];

	return view("velix-picker", { ...rest, children });
};
