// 右クリックか長押しで開くメニュー。開閉の状態は部品が持つ。OS のメニューがあれば、それを開く。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { useViewport } from "ruvo/app";
import { jsx } from "ruvo/jsx-runtime";
import type {
	ClickEvent, Component, ElementHandle, ElementProps, KeyEvent, VNode,
} from "ruvo/jsx-runtime";
import { hasDialog, openDialog } from "ruvo/native-dialog";
import { useEffect, useRef, useState } from "ruvo/state";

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
	/** メニューの上に出す見出し。 */
	title?: string;
	/** メニューを開いたときと閉じたときに呼ぶ。 */
	onOpen?: () => void;
	onClose?: () => void;
	/** `false` で、OS のメニューがあっても Ruvo が描く。 */
	native?: boolean;
};

type Position = { x: number; y: number };

/** 画面の端とメニューの間に残す幅。 */
const MARGIN = 8;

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

type MenuOptions = Pick<ContextMenuProps, "items" | "title" | "onOpen" | "onClose" | "native">;

/** メニューを開く関数と、Ruvo が描くときに表示する要素を返す。 */
export function useMenu(options: MenuOptions): {
	open: (x: number, y: number) => void;
	isOpen: boolean;
	menu: VNode | null;
} {
	const { items, title, onOpen, onClose, native } = options;
	const [at, setAt] = useState<Position | null>(null);
	/** 開いている OS のメニューを閉じる関数。 */
	const [shut, setShut] = useState<(() => void) | null>(null);
	const { width, height } = useViewport();
	const latest = useRef({ options, shut });

	latest.current = { options, shut };

	// 部品が消えたら、OS のメニューも残さない。
	useEffect(() => () => latest.current.shut?.(), []);

	const close = () => {
		setAt(null);
		onClose?.();
	};

	const open = (x: number, y: number): void => {
		if (items.length === 0) {
			return;
		}

		if (native === false || !hasDialog("menu")) {
			setAt({ x, y });
			onOpen?.();
			return;
		}

		const dismiss = openDialog({
			kind: "menu",
			title,
			at: [x, y],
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

	const menu = at
		&& jsx("view", {
			class: "ruvo-overlay ruvo-menu-overlay",
			ruvoBack: true,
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
			children: jsx("view", {
				class: "ruvo-panel ruvo-menu-panel",
				style: place(at, width, height),
				onPress: (event: ClickEvent) => event.stopPropagation(),
				children: [
					title === undefined
						? null
						: jsx("text", { class: "ruvo-menu-title", children: title }),
					items.map(row),
				],
			}),
		});

	return { open, isOpen: at !== null || shut !== null, menu };
}

/** 子の上で右クリックか長押しをすると、`items` のメニューを開く。 */
export const ContextMenu: Component<ContextMenuProps> = (props) => {
	const { items, title, onOpen, onClose, native, children, onContextMenu, ...rest } = props;
	const { open, menu } = useMenu({ items, title, onOpen, onClose, native });

	return jsx("view", {
		...rest,
		onContextMenu: (event: ClickEvent) => {
			onContextMenu?.(event);

			if (items.length > 0) {
				event.preventDefault();
				event.stopPropagation();
				open(event.x, event.y);
			}
		},
		children: [children, menu],
	});
};

export type MenuButtonProps = Omit<ElementProps["button"], "onPress" | "onClick"> & MenuOptions;

/** 押すとメニューを開くボタン。 */
export const MenuButton: Component<MenuButtonProps> = (props) => {
	const { items, title, onOpen, onClose, native, children, ...rest } = props;
	const button = useRef<ElementHandle | null>(null);
	const { open, isOpen, menu } = useMenu({ items, title, onOpen, onClose, native });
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
				onPress: () => button.current?.measureInWindow((x, y, _, height) => {
					open(x, y + height + 4);
				}),
				children,
			}),
			menu,
		],
	});
};
