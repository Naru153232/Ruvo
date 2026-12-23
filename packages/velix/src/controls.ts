// 仕様書12章のフォームと進行状況の部品。状態はアプリが持ち、部品は表示と通知だけをする。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { jsx } from "velix/jsx-runtime";
import type {
	Component,
	ElementProps,
	KeyEvent,
	PointerEvent,
	VNode,
} from "velix/jsx-runtime";
import { useEffect, useState } from "velix/state";

type ViewProps = ElementProps["view"];

/** 押したときの通知は `onChange` だけなので、`onPress` と `onClick` は指定できない。 */
export type ToggleProps = Omit<ViewProps, "onPress" | "onClick"> & {
	checked: boolean;
	/** 利用者が押したときに、次の状態を受け取る。 */
	onChange?: (checked: boolean) => void;
};

export type IconProps = Omit<ElementProps["image"], "alt" | "size"> & {
	/** 縦横の大きさ(px)。 */
	size?: number;
	/** 読み上げる名前。省略すると飾りとして扱う。 */
	label?: string;
};

export type SliderProps = ViewProps & {
	value: number;
	min?: number;
	max?: number;
	step?: number;
	onChange?: (value: number) => void;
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

/** 決まった大きさの画像。`src` には import した画像を渡す。 */
export const Icon: Component<IconProps> = (props) => {
	const { size = 24, label, style, ...rest } = props;
	const box = { width: size, height: size };

	return jsx("image", {
		...rest,
		alt: label,
		"aria-hidden": label === undefined ? true : undefined,
		style: typeof style === "string" ? `width: ${size}px; height: ${size}px; ${style}` : {
			...box,
			...style,
		},
	});
};

/** 範囲の中の値を、押す、ドラッグする、矢印キーで選ぶ。 */
export const Slider: Component<SliderProps> = (props) => {
	const { value, min = 0, max = 100, step = 1, onChange, disabled, ...rest } = props;
	/** ドラッグしているポインターの番号。ほかの指の操作は受けない。 */
	const [owner, setOwner] = useState<number | null>(null);

	useEffect(() => {
		if (disabled) {
			setOwner(null);
		}
	}, [disabled]);

	const span = max > min ? max - min : 0;
	const unit = step > 0 ? step : 1;

	/** 範囲に収める。数でなければ下限にする。 */
	const clamp = (next: number): number =>
		Number.isFinite(next) ? Math.min(Math.max(next, min), min + span) : min;

	const now = clamp(value);
	const percent = span > 0 ? ((now - min) / span) * 100 : 0;

	/** 変わったときだけ知らせる。 */
	const change = (next: number): void => {
		const clamped = clamp(next);

		if (clamped !== now) {
			onChange?.(clamped);
		}
	};

	/** 押した位置に一番近い刻みを選ぶ。 */
	const pick = (event: PointerEvent): void => {
		if (event.width <= 0) {
			return;
		}

		const ratio = Math.min(Math.max(event.offsetX / event.width, 0), 1);

		change(min + Math.round((ratio * span) / unit) * unit);
	};

	/** ドラッグしているポインターが離れたら終える。 */
	const release = (event: PointerEvent): void => {
		if (owner === event.pointerId) {
			setOwner(null);
		}
	};

	/** 矢印キーと支援技術の増減を処理する。 */
	const press = (event: KeyEvent): void => {
		const moves: Record<string, number> = {
			ArrowUp: now + unit,
			ArrowRight: now + unit,
			ArrowDown: now - unit,
			ArrowLeft: now - unit,
			Home: min,
			End: min + span,
		};
		const next = moves[event.key];

		if (next !== undefined && !disabled) {
			event.preventDefault();
			change(next);
		}
	};

	const fill = view("velix-slider-fill", { style: { width: `${percent}%` } });
	const track = view("velix-slider-track", { children: fill });
	const thumb = view("velix-slider-thumb", { style: { left: `${percent}%` } });

	return view("velix-slider", {
		role: "slider",
		"aria-valuemin": min,
		"aria-valuemax": min + span,
		"aria-valuenow": now,
		disabled,
		...rest,
		onPointerDown: (event: PointerEvent) => {
			if (owner !== null && owner !== event.pointerId) {
				return;
			}

			setOwner(event.pointerId);
			pick(event);
		},
		onPointerMove: (event: PointerEvent) => {
			if (owner === event.pointerId) {
				pick(event);
			}
		},
		onPointerUp: release,
		onPointerCancel: release,
		onKeyDown: press,
		children: [track, thumb],
	});
};
