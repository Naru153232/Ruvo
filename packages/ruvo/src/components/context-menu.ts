// 右クリックか長押しで開くメニュー。開閉の状態は部品が持つ。OS のメニューがあれば、それを開く。
// iOS と Android の長押しは、押した要素のプレビューを浮かせて Ruvo が描く。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { withParts } from "ruvo/jsx-runtime";
import type { Parts } from "ruvo/jsx-runtime";
import { useViewport } from "ruvo/app";
import { jsx } from "ruvo/jsx-runtime";
import { beside } from "ruvo/popover";
import type {
	Child, ClickEvent, Component, ElementHandle, ElementProps, KeyEvent, Style, VNode,
} from "ruvo/jsx-runtime";
import { Platform } from "ruvo/environment";
import { hasDialog, openDialog } from "ruvo/native-dialog";
import { useEffect, useRef, useState } from "ruvo/state";
import { useLingeringValue } from "ruvo/timer";

export type ContextMenuItem = {
	label: string;
	onPress: () => void;
	disabled?: boolean;
	/** 削除など、元に戻せない操作。赤い文字で表示する。 */
	destructive?: boolean;
	/** 選択中の印を付ける。 */
	checked?: boolean;
};

export type ContextMenuProps = ElementProps["view"] & {
	items: readonly ContextMenuItem[];
	/**
	 * `"dropdown"` は、右クリックや長押しではなく、押すと子の下にメニューを開く。
	 * 下に入りきらない位置では上に出る。省略すると `"context"`。
	 */
	mode?: "context" | "dropdown";
	/** メニューの上に出す見出し。 */
	title?: string;
	/** メニューを開いたときと閉じたときに呼ぶ。 */
	onOpen?: () => void;
	onClose?: () => void;
	/** `false` で、OS のメニューがあっても Ruvo が描く。 */
	native?: boolean;
	/**
	 * iOS と Android の長押しで浮かせて見せる中身。省略すると子。
	 * `false` でプレビューを出さず、OS のメニューを開く。`"dropdown"` では使わない。
	 */
	preview?: Child;
} & Parts<"overlay" | "panel" | "title" | "item" | "preview">;

/** `width` と `height` は、下に開くときの基準の要素の大きさ。 */
type Position = { x: number; y: number; width?: number; height?: number; lifted?: Lifted };

/** 浮かせるプレビュー。`box` は元の要素の位置と大きさ。 */
type Lifted = {
	box: { x: number; y: number; width: number; height: number };
	className?: string;
	style?: Style;
	children: Child;
};

/** 画面の端とメニューの間に残す幅。 */
const MARGIN = 8;

/** 閉じる動きの長さ(ミリ秒)。default.css の `ruvo-leaving` と合わせる。 */
const CLOSING = 150;

/**
 * 開いた点から、画面の広いほうへ伸びる位置を決める。
 * メニューの大きさは配置するまで分からないので、近い端からの距離で指定する。
 */
export function place(at: Position, width: number, height: number): Record<string, string> {
	const isRight = at.x > width / 2;
	const isLower = at.y > height / 2;
	const across = Math.max(isRight ? width - at.x : at.x, MARGIN);
	const down = Math.max(isLower ? height - at.y : at.y, MARGIN);

	return {
		[isRight ? "right" : "left"]: `${across}px`,
		[isLower ? "bottom" : "top"]: `${down}px`,
		"max-height": `${Math.max(height - down - MARGIN, 0)}px`,
	};
}

/** プレビューを出す位置と、その下に出すメニューの位置。 */
function arrange(
	box: Lifted["box"], rows: number, hasTitle: boolean,
	view: { width: number; height: number; safeArea: { top: number; bottom: number } },
): { scale: number; preview: Record<string, string>; menu: Record<string, string> } {
	const top = view.safeArea.top + MARGIN;
	const bottom = view.height - view.safeArea.bottom - MARGIN;
	const room = bottom - top;
	// メニューの高さは配置するまで分からないので、行の数から見積もる。
	const menu = rows * 44 + (hasTitle ? 32 : 0) + 32;
	const limit = Math.max(room - menu - MARGIN, room * 0.4);
	const scale = box.height > limit ? limit / box.height : 1;
	const height = box.height * scale;
	// メニューが下に入らないときは、プレビューを上へずらす。
	const y = Math.max(Math.min(box.y, bottom - menu - MARGIN - height), top);
	const isRight = box.x + box.width / 2 > view.width / 2;
	const across = Math.max(isRight ? view.width - box.x - box.width : box.x, MARGIN);
	const side = isRight ? "right" : "left";
	const under = y + height + MARGIN;

	return {
		scale,
		preview: {
			[side]: `${across}px`,
			top: `${y}px`,
			width: `${box.width * scale}px`,
			height: `${height}px`,
		},
		menu: {
			[side]: `${across}px`,
			top: `${under}px`,
			"max-height": `${Math.max(bottom - under, 0)}px`,
		},
	};
}

/** 元の要素と同じ大きさで描くためのスタイルを足す。 */
function sized(style: Style | undefined, box: Lifted["box"], scale: number): Style {
	const fixed = {
		width: `${box.width}px`,
		height: `${box.height}px`,
		margin: "0",
		transform: `scale(${scale})`,
		"transform-origin": "0 0",
	};

	if (typeof style === "string") {
		const added = Object.entries(fixed).map(([name, value]) => `${name}:${value}`).join(";");

		return `${style};${added}`;
	}

	return { ...style, ...fixed };
}

/** 下に入る余裕があれば下、なければ広いほう。 */
function dropSide(at: Position, height: number): "top" | "bottom" {
	const below = height - at.y - at.height!;

	return below >= Math.min(at.y, 240) ? "bottom" : "top";
}

type MenuOptions = Pick<ContextMenuProps, "items" | "title" | "onOpen" | "onClose" | "native">;

/** メニューを開く関数と、Ruvo が描くときに表示する要素を返す。 */
export function useMenu(options: MenuOptions): {
	open: (x: number, y: number) => void;
	lift: (x: number, y: number, lifted: Lifted) => void;
	drop: (x: number, y: number, width: number, height: number) => void;
	isOpen: boolean;
	menu: VNode | null;
} {
	const { items, title, onOpen, onClose, native } = options;
	const [at, setAt] = useState<Position | null>(null);
	/** 開いている OS のメニューを閉じる関数。 */
	const [shut, setShut] = useState<(() => void) | null>(null);
	const viewport = useViewport();
	const { width, height } = viewport;
	const latest = useRef({ options, shut });

	latest.current = { options, shut };

	// 部品が消えたら、OS のメニューも残さない。
	useEffect(() => () => latest.current.shut?.(), []);

	const close = () => {
		setAt(null);
		onClose?.();
	};

	/** `point` は OS のメニューを開く点。`anchor` は Ruvo が描くときの位置。 */
	const show = (point: Position, anchor: Position): void => {
		if (items.length === 0) {
			return;
		}

		if (native === false || !hasDialog("menu")) {
			setAt(anchor);
			onOpen?.();
			return;
		}

		const dismiss = openDialog({
			kind: "menu",
			title,
			at: [point.x, point.y],
			cancelable: true,
			buttons: items.map(({ label, disabled, destructive, checked }) => ({
				label, disabled, checked, role: destructive ? "destructive" : undefined,
			})),
		}, ({ button }) => {
			// 開いた後に描き直していても、最新の処理を呼ぶ。
			const now = latest.current.options;

			setShut(null);
			now.onClose?.();

			if (button !== null) {
				now.items[button]?.onPress();
			}
		});

		setShut(() => dismiss);
		onOpen?.();
	};

	const open = (x: number, y: number): void => show({ x, y }, { x, y });

	/** 要素のプレビューを浮かせて開く。OS のメニューはプレビューを出せないので、Ruvo が描く。 */
	const lift = (x: number, y: number, lifted: Lifted): void => {
		if (items.length === 0) {
			return;
		}

		setAt({ x, y, lifted });
		onOpen?.();
	};

	/** 要素のすぐ下に開く。 */
	const drop = (x: number, y: number, w: number, h: number): void =>
		show({ x, y: y + h + 4 }, { x, y, width: w, height: h });

	/** メニューの1行。 */
	const row = (item: ContextMenuItem, index: number): VNode =>
		jsx(
			"button",
			{
				class: item.destructive
					? "ruvo-menu-item ruvo-menu-destructive"
					: "ruvo-menu-item",
				disabled: item.disabled,
				"aria-checked": item.checked,
				onPress: (event: ClickEvent) => {
					event.stopPropagation();
					close();
					item.onPress();
				},
				children: item.checked ? `✓ ${item.label}` : item.label,
			},
			index,
		);

	const shown = useLingeringValue(at, CLOSING);
	const closing = at === null;

	const lifted = shown?.lifted;
	const placed = lifted
		? arrange(lifted.box, items.length, title !== undefined, viewport)
		: null;
	const overlayClass = lifted
		? "ruvo-overlay ruvo-menu-overlay ruvo-menu-lifted"
		: "ruvo-overlay ruvo-menu-overlay";

	/** 浮かせたプレビュー。押すと背景と同じく閉じる。 */
	const lifting = lifted && placed
		? jsx("view", {
			class: "ruvo-menu-preview",
			style: placed.preview,
			pointerEvents: "none",
			children: jsx("view", {
				class: lifted.className,
				style: sized(lifted.style, lifted.box, placed.scale),
				children: lifted.children,
			}),
		})
		: null;

	const menu = shown
		&& jsx("view", {
			class: closing ? `${overlayClass} ruvo-leaving` : overlayClass,
			ruvoBack: closing ? undefined : true,
			// 後ろのスクロールと、この部品を中に持つ要素の指の操作を止める。
			"data-ruvo-modal": closing ? undefined : true,
			pointerEvents: closing ? "none" : undefined,
			// 外側の部品に、背景の操作を伝えない。
			onPress: (event: ClickEvent) => {
				event.stopPropagation();
				close();
			},
			onContextMenu: (event: ClickEvent) => {
				event.preventDefault();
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
			children: [
				lifting,
				jsx("view", {
					class: "ruvo-panel ruvo-menu-panel",
					style: placed?.menu ?? (shown.height === undefined
						? place(shown, width, height)
						: beside(
							{ x: shown.x, y: shown.y, width: shown.width!, height: shown.height },
							width, height, dropSide(shown, height),
						)),
					onPress: (event: ClickEvent) => event.stopPropagation(),
					children: [
						title === undefined
							? null
							: jsx("text", { class: "ruvo-menu-title", children: title }),
						items.map(row),
					],
				}),
			],
		});

	return { open, lift, drop, isOpen: at !== null || shut !== null, menu };
}

/** 子の上で右クリックか長押しをすると、`items` のメニューを開く。 */
export const ContextMenu: Component<ContextMenuProps> = (props) => {
	const {
		items, title, onOpen, onClose, native, children, onContextMenu, onPress,
		preview, mode = "context", class: given, className, ...rest
	} = props;
	const { open, lift, drop, isOpen, menu } = useMenu({ items, title, onOpen, onClose, native });
	const anchor = useRef<ElementHandle | null>(null);
	/** アプリの `ref` にも、同じ要素を渡す。 */
	const outer = useRef(rest.ref);

	outer.current = rest.ref;

	const attach = useRef((element: ElementHandle | null): void => {
		anchor.current = element;

		const given = outer.current;

		if (typeof given === "function") {
			given(element);
		} else if (given) {
			given.current = element;
		}
	}).current;

	if (mode === "dropdown") {
		const scope: Record<string, unknown> = { ruvoFocusScope: true };

		return jsx("view", {
			...rest,
			...scope,
			class: ["ruvo-menu-anchor", className ?? given].filter(Boolean).join(" "),
			ref: attach,
			"aria-expanded": isOpen,
			onPress: (event: ClickEvent) => {
				onPress?.(event);
				event.stopPropagation();
				anchor.current?.measureInWindow(drop);
			},
			children: [children, menu],
		});
	}

	return jsx("view", {
		...rest,
		class: className ?? given,
		ref: attach,
		onPress,
		onContextMenu: (event: ClickEvent) => {
			onContextMenu?.(event);

			if (items.length === 0) {
				return;
			}

			event.preventDefault();
			event.stopPropagation();

			const { x, y } = event;

			if (preview === false || !Platform.isMobile || !anchor.current) {
				open(x, y);
				return;
			}

			anchor.current.measureInWindow((left, top, width, height) => {
				lift(x, y, {
					box: { x: left, y: top, width, height },
					className: className ?? given,
					style: rest.style,
					children: preview ?? children,
				});
			});
		},
		children: [children, menu],
	});
};

export type MenuButtonProps = Omit<ElementProps["button"], "onPress" | "onClick"> & MenuOptions & Parts<"overlay" | "panel" | "title" | "item">;

/** 押すとメニューを開くボタン。 */
export const MenuButton: Component<MenuButtonProps> = (props) => {
	const { items, title, onOpen, onClose, native, children, ...rest } = props;
	const button = useRef<ElementHandle | null>(null);
	const { drop, isOpen, menu } = useMenu({ items, title, onOpen, onClose, native });
	const scope: Record<string, unknown> = { ruvoFocusScope: true };

	return jsx("view", {
		class: "ruvo-menu-anchor",
		...scope,
		children: [
			jsx("button", {
				"aria-expanded": isOpen,
				...rest,
				ref: button,
				// ボタンのすぐ下に開く。
				onPress: () => button.current?.measureInWindow(drop),
				children,
			}),
			menu,
		],
	});
};

withParts(ContextMenu, {
	overlay: "ruvo-menu-overlay",
	panel: "ruvo-menu-panel",
	title: "ruvo-menu-title",
	item: "ruvo-menu-item",
	preview: "ruvo-menu-preview",
}, true);
withParts(MenuButton, {
	overlay: "ruvo-menu-overlay",
	panel: "ruvo-menu-panel",
	title: "ruvo-menu-title",
	item: "ruvo-menu-item",
}, true);
