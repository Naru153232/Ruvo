// 要素のそばに小さな面を出す部品。吹き出しと、短い説明。
import { useViewport } from "ruvo/app";
import { jsx } from "ruvo/jsx-runtime";
import type {
	Child, ClickEvent, Component, ElementHandle, ElementProps, KeyEvent, PointerEvent,
} from "ruvo/jsx-runtime";
import { useEffect, useRef, useState } from "ruvo/state";
import { clock, useLingeringValue } from "ruvo/timer";

type ViewProps = ElementProps["view"];
type Box = { x: number; y: number; width: number; height: number };

export type PopoverProps = ViewProps & {
	visible: boolean;
	/** 外側を押すか、Escape か戻る操作をすると呼ぶ。閉じるのはアプリが行う。 */
	onClose?: () => void;
	/** 閉じる動きが終わって、面が消えたときに呼ぶ。 */
	onDismiss?: () => void;
	/** 出す面の中身。`children` は、面が指す要素。 */
	content: Child;
	/** 出す側。省略すると、広いほうの上か下。 */
	placement?: "top" | "bottom";
};

export type TooltipProps = ViewProps & {
	/** 説明の文字。支援技術には、要素の説明として伝わる。 */
	label: string;
	/** マウスを重ねてから出すまでの時間(ミリ秒)。省略すると 500。 */
	delay?: number;
	placement?: "top" | "bottom";
};

/** 要素と面、面と画面の端の間に残す幅。 */
const GAP = 8;

/** 閉じる動きの長さ(ミリ秒)。default.css の `ruvo-leaving` と合わせる。 */
const CLOSING = 150;

/** 指す要素の上か下で、画面からはみ出さない側に寄せた位置を返す。 */
export function beside(
	box: Box, width: number, height: number, placement?: "top" | "bottom",
): Record<string, string> {
	const above = placement
		? placement === "top"
		: box.y + box.height / 2 > height / 2;
	const isRight = box.x + box.width / 2 > width / 2;
	const across = Math.max(isRight ? width - box.x - box.width : box.x, GAP);
	const down = Math.max(above ? height - box.y : box.y + box.height, 0) + GAP;

	return {
		[isRight ? "right" : "left"]: `${across}px`,
		[above ? "bottom" : "top"]: `${down}px`,
		"max-width": `${Math.max(width - across - GAP, 0)}px`,
		"max-height": `${Math.max(height - down - GAP, 0)}px`,
	};
}

/** 要素のそばに、好きな中身の面を出す。 */
export const Popover: Component<PopoverProps> = (props) => {
	const { visible, onClose, onDismiss, content, placement, children, ...rest } = props;
	const anchor = useRef<ElementHandle | null>(null);
	const [box, setBox] = useState<Box | null>(null);
	const { width, height } = useViewport();

	// 開いたときと画面の大きさが変わったときに、指す要素の位置を調べる。
	useEffect(() => {
		if (visible) {
			anchor.current?.measureInWindow((x, y, w, h) => {
				setBox({ x, y, width: w, height: h });
			});
		} else {
			setBox(null);
		}
	}, [visible, width, height]);

	const at = useLingeringValue(visible ? box : null, CLOSING);
	const closing = !visible;
	const isShown = at !== null;
	const dismissed = useRef(onDismiss);

	dismissed.current = onDismiss;

	useEffect(() => {
		if (isShown) {
			return () => dismissed.current?.();
		}

		return;
	}, [isShown]);

	const panel = at
		? jsx("view", {
			class: closing
				? "ruvo-overlay ruvo-menu-overlay ruvo-leaving"
				: "ruvo-overlay ruvo-menu-overlay",
			ruvoBack: closing ? undefined : true,
			"data-ruvo-modal": closing ? undefined : true,
			pointerEvents: closing ? "none" : undefined,
			onPress: (event: ClickEvent) => {
				event.stopPropagation();
				onClose?.();
			},
			onKeyDown: (event: KeyEvent) => {
				if (event.key === "Escape" || event.key === "GoBack") {
					event.preventDefault();
					event.stopPropagation();
					onClose?.();
				}
			},
			children: jsx("view", {
				class: "ruvo-panel ruvo-popover",
				role: "dialog",
				style: beside(at, width, height, placement),
				onPress: (event: ClickEvent) => event.stopPropagation(),
				children: content,
			}),
		})
		: null;

	return jsx("view", { ...rest, ref: anchor, children: [children, panel] });
};

/** マウスを重ねるか長押しすると、短い説明を出す。 */
export const Tooltip: Component<TooltipProps> = (props) => {
	const {
		label, delay = 500, placement, children, onPointerEnter, onPointerLeave, onLongPress,
		onPressOut, ...rest
	} = props;
	const anchor = useRef<ElementHandle | null>(null);
	const timer = useRef<number | undefined>(undefined);
	const [box, setBox] = useState<Box | null>(null);
	const { width, height } = useViewport();
	const show = (): void => anchor.current?.measureInWindow((x, y, w, h) => {
		setBox({ x, y, width: w, height: h });
	});
	const hide = (): void => {
		if (timer.current !== undefined) {
			clock.clearTimeout(timer.current);
			timer.current = undefined;
		}

		setBox(null);
	};

	useEffect(() => hide, []);

	const at = useLingeringValue(box, CLOSING);

	return jsx("view", {
		"aria-description": label,
		...rest,
		ref: anchor,
		onPointerEnter: (event: PointerEvent) => {
			onPointerEnter?.(event);

			if (event.pointerType === "mouse") {
				timer.current = clock.setTimeout(show, delay);
			}
		},
		onPointerLeave: (event: PointerEvent) => {
			onPointerLeave?.(event);
			hide();
		},
		onLongPress: (event: ClickEvent) => {
			onLongPress?.(event);
			show();
		},
		onPressOut: (event: PointerEvent) => {
			onPressOut?.(event);
			hide();
		},
		children: [
			children,
			at && jsx("view", {
				class: box ? "ruvo-tooltip" : "ruvo-tooltip ruvo-leaving",
				"aria-hidden": true,
				style: beside(at, width, height, placement),
				children: jsx("text", { children: label }),
			}),
		],
	});
};
