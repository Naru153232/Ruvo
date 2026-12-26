// 右クリックか長押しで開くメニュー。開閉の状態は部品が持つ。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { useViewport } from "ruvo/app";
import { jsx } from "ruvo/jsx-runtime";
import type { ClickEvent, Component, ElementProps, KeyEvent, VNode } from "ruvo/jsx-runtime";
import { useState } from "ruvo/state";

export type ContextMenuItem = {
	label: string;
	onPress: () => void;
	disabled?: boolean;
	/** 削除など、元に戻せない操作。赤い文字で表示する。 */
	destructive?: boolean;
};

export type ContextMenuProps = ElementProps["view"] & {
	items: readonly ContextMenuItem[];
	/** メニューの上に出す見出し。 */
	title?: string;
	/** メニューを開いたときと閉じたときに呼ぶ。 */
	onOpen?: () => void;
	onClose?: () => void;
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

/** 子の上で右クリックか長押しをすると、`items` のメニューを開く。 */
export const ContextMenu: Component<ContextMenuProps> = (props) => {
	const { items, title, onOpen, onClose, children, onContextMenu, ...rest } = props;
	const [at, setAt] = useState<Position | null>(null);
	const { width, height } = useViewport();
	const close = () => {
		setAt(null);
		onClose?.();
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
				onPress: (event: ClickEvent) => {
					event.stopPropagation();
					close();
					item.onPress();
				},
				children: item.label,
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

	return jsx("view", {
		...rest,
		onContextMenu: (event: ClickEvent) => {
			onContextMenu?.(event);

			if (items.length > 0) {
				event.preventDefault();
				event.stopPropagation();
				setAt({ x: event.x, y: event.y });
				onOpen?.();
			}
		},
		children: [children, menu],
	});
};
