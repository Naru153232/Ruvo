// 仕様書12章の、画面に重ねて表示する部品。開閉の状態はアプリが持つ。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { jsx } from "velix/jsx-runtime";
import type { ClickEvent, Component, ElementProps, KeyEvent, VNode } from "velix/jsx-runtime";

type ViewProps = ElementProps["view"];

export type ModalProps = Omit<ViewProps, "onPress" | "onClick"> & {
	visible: boolean;
	/** 背景を押すか、Escape か戻る操作をすると呼ぶ。閉じるのはアプリが行う。 */
	onClose?: () => void;
};

export type DrawerProps = ModalProps & { side?: "left" | "right" };

/** 背景と、その上の面を作る。属性と子は面に渡す。 */
function overlay(kind: string, props: ModalProps): VNode | null {
	const { visible, onClose, class: given, className, ...rest } = props;

	if (!visible) {
		return null;
	}

	const names = [`velix-panel velix-${kind}-panel`, className ?? given].filter(Boolean).join(" ");
	const panel = jsx("view", {
		// `aria-label` があれば、支援技術にダイアログの名前として伝える。
		role: "dialog",
		...rest,
		class: names,
		// 面の上の操作が、背景を押したことにならないようにする。
		onPress: (event: ClickEvent) => event.stopPropagation(),
	});

	return jsx("view", {
		class: `velix-overlay velix-${kind}-overlay`,
		// 閉じられる間は、Escape と OS の戻る操作の届け先になる。
		velixBack: onClose ? true : undefined,
		// Engine が、フォーカスと読み上げをこの中に閉じ込める。
		"data-velix-modal": true,
		onPress: () => onClose?.(),
		onKeyDown: (event: KeyEvent) => {
			if (event.key === "Escape" || event.key === "GoBack") {
				event.preventDefault();
				event.stopPropagation();
				onClose?.();
			}
		},
		children: panel,
	});
}

/** 画面全体を覆う。 */
export const Modal: Component<ModalProps> = (props) => overlay("modal", props);

/** 中央に小さく表示して、確認や入力を求める。 */
export const Dialog: Component<ModalProps> = (props) => overlay("dialog", props);

/** 画面の下から表示する。 */
export const Sheet: Component<ModalProps> = (props) => overlay("sheet", props);

/** 画面の左か右に表示する。省略すると左。 */
export const Drawer: Component<DrawerProps> = (props) => {
	const { side = "left", ...rest } = props;

	return overlay(side === "right" ? "drawer-right" : "drawer", rest);
};
