// `velix/jsx-runtime`: JSX が呼ぶ関数と型。実行時の import を持たず、特定の JS エンジンに依存しない。

export type Key = string | number;
export type Child = VNode | string | number | boolean | null | undefined | Child[];
export type Component<P = any> = (props: P) => Child;

export type VNode = {
	type: string | Component;
	props: Record<string, any>;
	key: Key | null;
};

/** `<>…</>` の型が通るようコンポーネント型にしているが、実体は目印。 */
export const Fragment: Component<{ children?: Child }> = Symbol.for("velix.fragment") as never;

/** JSX 要素を作る。 */
export function jsx(type: VNode["type"], props: Record<string, any>, key?: Key): VNode {
	return { type, props, key: key ?? null };
}

export const jsxs: typeof jsx = jsx;

export type PointerEvent = {
	type: string;
	pointerId: number;
	x: number;
	y: number;
	pointerType: "mouse" | "touch" | "pen";
	button: number;
	stopPropagation(): void;
	preventDefault(): void;
};

export type ClickEvent = {
	type: string;
	x: number;
	y: number;
	stopPropagation(): void;
	preventDefault(): void;
};
export type FocusEvent = { type: string; stopPropagation(): void; preventDefault(): void };
export type KeyEvent = {
	type: string;
	key: string;
	code: string;
	repeat: boolean;
	shiftKey: boolean;
	ctrlKey: boolean;
	altKey: boolean;
	metaKey: boolean;
	stopPropagation(): void;
	preventDefault(): void;
};
export type ScrollEvent = {
	type: string;
	left: number;
	top: number;
	stopPropagation(): void;
	preventDefault(): void;
};
export type InputEvent = {
	type: string;
	value: string;
	stopPropagation(): void;
	preventDefault(): void;
};

export type Style = string | Record<string, string | number | null | undefined>;

type BaseProps = {
	key?: Key;
	class?: string;
	className?: string;
	/** 読み上げる名前。アイコンだけのボタンにも指定できる。 */
	"aria-label"?: string;
	/** 装飾目的の部分を読み上げ対象から外す。 */
	"aria-hidden"?: boolean;
	/**
	 * 簡略化した指定。優先順位は CSS ファイル(`!important` を除く) < 簡略化した指定 < `style`。
	 * 数値の長さは px。
	 */
	center?: boolean;
	gap?: number | string;
	padding?: number | string;
	/** 文字の大きさ。子の文字にも継承する。 */
	size?: number | string;
	weight?: "normal" | "medium" | "semibold" | "bold" | number;
	style?: Style;
	children?: Child;
	/** クリックまたはタップ。 */
	onPress?: (event: ClickEvent) => void;
	onClick?: (event: ClickEvent) => void;
	onLongPress?: (event: ClickEvent) => void;
	onPointerDown?: (event: PointerEvent) => void;
	onPointerMove?: (event: PointerEvent) => void;
	onPointerUp?: (event: PointerEvent) => void;
	onPointerCancel?: (event: PointerEvent) => void;
	onFocus?: (event: FocusEvent) => void;
	onBlur?: (event: FocusEvent) => void;
	onKeyDown?: (event: KeyEvent) => void;
	onKeyUp?: (event: KeyEvent) => void;
	onScroll?: (event: ScrollEvent) => void;
};

export type ElementProps = {
	view: BaseProps;
	text: BaseProps;
	button: BaseProps & { disabled?: boolean };
	input: BaseProps & {
		type?: "text" | "password" | "number" | "email" | "url" | "tel" | "search";
		value?: string;
		placeholder?: string;
		disabled?: boolean;
		onInput?: (event: InputEvent) => void;
	};
	image: BaseProps & { src: string; alt?: string };
};

export declare namespace JSX {
	type Element = VNode;
	type ElementType = string | Component;
	interface ElementChildrenAttribute {
		children: {};
	}
	interface IntrinsicAttributes {
		key?: Key;
	}
	interface IntrinsicElements extends ElementProps {}
}
