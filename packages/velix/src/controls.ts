// 仕様書12章のフォームと進行状況の部品。状態はアプリが持ち、部品は表示と通知だけをする。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { jsx } from "velix/jsx-runtime";
import type { Component, ElementProps, VNode } from "velix/jsx-runtime";

type ViewProps = ElementProps["view"];

/** 押したときの通知は `onChange` だけなので、`onPress` と `onClick` は指定できない。 */
export type ToggleProps = Omit<ViewProps, "onPress" | "onClick"> & {
	checked: boolean;
	/** 利用者が押したときに、次の状態を受け取る。 */
	onChange?: (checked: boolean) => void;
};

export type ProgressProps = ViewProps & { value: number; max?: number };

/** 既定のクラスをアプリのクラスの前に付けて View を作る。 */
function view(name: string, props: ViewProps): VNode {
	const { class: given, className, ...rest } = props;
	const names = [name, className ?? given].filter(Boolean).join(" ");

	return jsx("view", { ...rest, class: names });
}

/** 印と中身を持つ、押して切り替える部品を作る。 */
function toggle(role: "checkbox" | "radio" | "switch", props: ToggleProps): VNode {
	const { checked, onChange, children, ...rest } = props;
	// 印の中の要素は、チェックの形やスイッチのつまみになる。
	const knob = view(`velix-${role}-knob`, {});
	const mark = view(`velix-${role}-mark`, { "aria-hidden": true, children: knob });
	const name = checked ? `velix-${role} velix-checked` : `velix-${role}`;

	// `checked` は型にない属性で、CSS の `:checked` が参照する。
	const state = { role, checked, "aria-checked": checked };

	return view(name, {
		...state,
		...rest,
		onPress: () => {
			// 選択中のラジオボタンは、押しても解除しない。
			if (role === "radio" && checked) {
				return;
			}

			onChange?.(!checked);
		},
		children: [mark, children],
	});
}

/** 選ぶ、外すを切り替える。 */
export const Checkbox: Component<ToggleProps> = (props) => toggle("checkbox", props);

/** いくつかの中から1つを選ぶ。 */
export const Radio: Component<ToggleProps> = (props) => toggle("radio", props);

/** 設定の入り切りを切り替える。 */
export const Switch: Component<ToggleProps> = (props) => toggle("switch", props);

/** 全体のうち終わった割合を棒で示す。 */
export const Progress: Component<ProgressProps> = (props) => {
	const { value, max = 1, ...rest } = props;
	const limit = Number.isFinite(max) && max > 0 ? max : 1;
	const now = Number.isFinite(value) ? Math.min(Math.max(value, 0), limit) : 0;
	const width = (now / limit) * 100;

	return view("velix-progress", {
		role: "progressbar",
		"aria-valuemin": 0,
		"aria-valuemax": limit,
		"aria-valuenow": now,
		...rest,
		children: view("velix-progress-bar", { style: { width: `${width}%` } }),
	});
};

/** 終わりの分からない処理中を示す。`aria-label` で内容を伝える。 */
export const Spinner: Component<ViewProps> = (props) =>
	view("velix-spinner", {
		role: "progressbar",
		...props,
		children: view("velix-spinner-dot", {}),
	});
