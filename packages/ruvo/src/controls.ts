// 仕様書12章のフォームと進行状況の部品。状態はアプリが持ち、部品は表示と通知だけをする。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { styleText } from "ruvo/props";
import { jsx } from "ruvo/jsx-runtime";
import type {
	Component,
	ElementProps,
	KeyEvent,
	PointerEvent,
	VNode,
} from "ruvo/jsx-runtime";
import { useEffect, useState } from "ruvo/state";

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
	/** 絵柄を塗る色。省略すると画像の色のまま。 */
	color?: string;
};

export type SliderProps = ViewProps & {
	value: number;
	min?: number;
	max?: number;
	step?: number;
	onChange?: (value: number) => void;
};

export type ProgressProps = ViewProps & { value: number; max?: number };

export type SkeletonProps = ViewProps & {
	/** 横幅。数値は px。省略すると親の幅。 */
	width?: number | string;
	/** 1本の高さ。省略すると 16px。 */
	height?: number | string;
	/** 角の丸み(px)。丸い形は幅と高さの半分にする。 */
	radius?: number;
	/** 文字の行のように並べる本数。最後の行は短くする。 */
	lines?: number;
};

/** 既定のクラスをアプリのクラスの前に付けて View を作る。 */
function view(name: string, props: ViewProps): VNode {
	const { class: given, className, ...rest } = props;
	const names = [name, className ?? given].filter(Boolean).join(" ");

	const { key, ...attributes } = rest;

	return jsx("view", { ...attributes, class: names }, key);
}

/** 印と中身を持つ、押して切り替える部品を作る。 */
function toggle(role: "checkbox" | "radio" | "switch", props: ToggleProps): VNode {
	const { checked, onChange, children, ...rest } = props;
	// 印の中の要素は、チェックの形やスイッチのつまみになる。
	const knob = view(`ruvo-${role}-knob`, {});
	const mark = view(`ruvo-${role}-mark`, { "aria-hidden": true, children: knob });
	const name = checked ? `ruvo-${role} ruvo-checked` : `ruvo-${role}`;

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

	return view("ruvo-progress", {
		role: "progressbar",
		"aria-valuemin": 0,
		"aria-valuemax": limit,
		"aria-valuenow": now,
		...rest,
		children: view("ruvo-progress-bar", { style: { width: `${width}%` } }),
	});
};

/** 終わりの分からない処理中を示す。`aria-label` で内容を伝える。 */
export const Spinner: Component<ViewProps> = (props) =>
	view("ruvo-spinner", {
		role: "progressbar",
		...props,
		children: view("ruvo-spinner-dot", {}),
	});

/** 読み込み中の内容の形を、点滅する面で先に示す。飾りなので読み上げない。 */
export const Skeleton: Component<SkeletonProps> = (props) => {
	const { width, height = 16, radius, lines = 1, style, ...rest } = props;
	const box: Record<string, string | number> = { height: px(height) };

	if (width !== undefined) {
		box.width = px(width);
	}

	if (radius !== undefined) {
		box["border-radius"] = px(radius);
	}

	if (lines <= 1) {
		return view("ruvo-skeleton", {
			"aria-hidden": true,
			...rest,
			// 文字列の style は、大きさの宣言の後ろに足して優先する。
			style: typeof style === "string" ? `${styleText(box)}; ${style}` : { ...box, ...style },
		});
	}

	const bars = Array.from({ length: lines }, (_, i) =>
		view("ruvo-skeleton", {
			key: i,
			style: i === lines - 1 ? { ...box, width: "60%" } : box,
		}),
	);

	return view("ruvo-skeleton-lines", { "aria-hidden": true, ...rest, style, children: bars });
};

/** 数値を px の長さにする。 */
function px(value: number | string): string {
	return typeof value === "number" ? `${value}px` : value;
}

/** 決まった大きさの画像。`src` には import した画像を渡す。 */
export const Icon: Component<IconProps> = (props) => {
	const { size = 24, label, color, style, ...rest } = props;
	const box = { width: size, height: size, ...(color === undefined ? {} : { tintColor: color }) };
	// ほかの部品と同じ `aria-label` でも、読み上げる名前を指定できる。
	const name = label ?? rest["aria-label"];

	return jsx("image", {
		...rest,
		alt: name,
		"aria-hidden": name === undefined ? true : undefined,
		style: typeof style === "string"
			? `width: ${size}px; height: ${size}px; ${color === undefined ? "" : `tint-color: ${color}; `}${style}`
			: {
			...box,
			...style,
		},
	});
};

/** 小数点より後ろの桁数を返す。 */
function decimals(value: number): number {
	const [digits = "", exponent = "0"] = String(value).split("e");

	return Math.max((digits.split(".")[1]?.length ?? 0) - Number(exponent), 0);
}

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
	const digits = Math.min(Math.max(decimals(min), decimals(unit)), 100);

	/** 下限から数えた段。小数の誤差で段の少し横にある値は、その段とみなす。 */
	const steps = (distance: number): number => {
		const count = distance / unit;
		const nearest = Math.round(count);

		return Math.abs(count - nearest) < 1e-9 * Math.max(nearest, 1) ? nearest : count;
	};

	/** 範囲に収まる最後の段。HTML の range と同じく、上限が段になければ上限には届かない。 */
	const last = Math.floor(steps(span));

	/** 段の値。0.1 の 3 段目が 0.30000000000000004 にならないよう、刻みの桁に丸める。 */
	const at = (count: number): number =>
		Number((min + Math.min(Math.max(count, 0), last) * unit).toFixed(digits));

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

		change(at(Math.round(steps(ratio * span))));
	};

	/** ドラッグしているポインターが離れたら終える。 */
	const release = (event: PointerEvent): void => {
		if (owner === event.pointerId) {
			setOwner(null);
		}
	};

	/** 矢印キーと支援技術の増減を処理する。 */
	const press = (event: KeyEvent): void => {
		const here = steps(now - min);
		// 上限が段の間にあるときも、増やす操作で値を減らさない。
		const up = Math.max(at(Math.floor(here) + 1), now);
		const down = at(Math.ceil(here) - 1);
		const moves: Record<string, number> = {
			ArrowUp: up,
			ArrowRight: up,
			ArrowDown: down,
			ArrowLeft: down,
			Home: min,
			End: at(last),
		};
		const next = moves[event.key];

		if (next !== undefined && !disabled) {
			event.preventDefault();
			change(next);
		}
	};

	const fill = view("ruvo-slider-fill", { style: { width: `${percent}%` } });
	const track = view("ruvo-slider-track", { children: fill });
	const thumb = view("ruvo-slider-thumb", { style: { left: `${percent}%` } });

	return view("ruvo-slider", {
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
