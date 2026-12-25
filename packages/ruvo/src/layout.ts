// 仕様書12章のレイアウト部品。View にクラスを付けて組み合わせるだけにする。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { jsx } from "ruvo/jsx-runtime";
import type { Child, Component, ElementProps, Key, Style, VNode } from "ruvo/jsx-runtime";

type ViewProps = ElementProps["view"];

/** 既定のクラスをアプリのクラスの前に付けて View を作る。 */
function view(name: string, props: ViewProps): VNode {
	const { class: given, className, ...rest } = props;
	const names = [name, className ?? given].filter(Boolean).join(" ");

	return jsx("view", { ...rest, class: names });
}

/** 子を横に並べる。 */
export const Row: Component<ViewProps> = (props) => view("ruvo-row", props);

/** 子を縦に並べる。 */
export const Column: Component<ViewProps> = (props) => view("ruvo-column", props);

/** 中身が収まらないときにスクロールする。`horizontal` で横向きにする。 */
export const ScrollView: Component<ViewProps & { horizontal?: boolean }> = (props) => {
	const { horizontal, ...rest } = props;

	return view(horizontal ? "ruvo-scroll-view ruvo-horizontal" : "ruvo-scroll-view", rest);
};

export type Edge = "top" | "right" | "bottom" | "left";

export type SafeAreaViewProps = ViewProps & {
	/** 避ける辺。省略すると4辺すべて。 */
	edges?: readonly Edge[];
};

/**
 * 切り欠き、ステータスバー、ホームバー、キーボードを自動で避けて中身を置く。
 * 幅は Engine が画面の状態から決めるので、回転や大きさの変化にも追従する。
 */
export const SafeAreaView: Component<SafeAreaViewProps> = (props) => {
	const { edges = ["top", "right", "bottom", "left"], ...rest } = props;
	const sides = edges.map((edge) => `ruvo-safe-${edge}`);

	return view(["ruvo-safe-area", ...sides].join(" "), rest);
};

/**
 * キーボードの高さだけ下を空けて、入力欄が隠れないようにする。画面の下まで届く枠に使う。
 * 切り欠きも避けるときは `SafeAreaView` を使う。そちらもキーボードを避ける。
 */
export const KeyboardAvoidingView: Component<ViewProps> = (props) =>
	view("ruvo-keyboard-avoiding", props);

export type GlassViewProps = ViewProps & {
	/** `clear` は背景がより透ける。省略すると `regular`。 */
	variant?: "regular" | "clear";
	/** ガラスに重ねる色。透ける色を指定する。 */
	tint?: string;
};

/**
 * 後ろをぼかす半透明の面。どの OS でも子に部品を置ける。
 * iOS 26 以降は OS の Liquid Glass になり、ほかは Ruvo がぼかして描く。
 */
export const GlassView: Component<GlassViewProps> = (props) => {
	const { variant = "regular", tint, style, ...rest } = props;
	const name = variant === "clear" ? "ruvo-glass ruvo-glass-clear" : "ruvo-glass";
	let shown = style;

	// 後に書いた `style` の指定が勝つ。
	if (tint !== undefined) {
		shown = typeof style === "string"
			? `background-color: ${tint}; ${style}`
			: { backgroundColor: tint, ...style };
	}

	// data-glass を持つ要素は、iOS 26 以降で Engine が OS のガラスにする。
	return view(name, {
		...rest,
		style: shown,
		"data-glass": variant,
		"data-tint": tint,
	} as ViewProps);
};

/** 広い画面で中身の幅を抑えて中央に置く。 */
export const Container: Component<ViewProps> = (props) => view("ruvo-container", props);

/** 並びの残りの空間を埋める。 */
export const Spacer: Component<ViewProps> = (props) =>
	view("ruvo-spacer", { "aria-hidden": true, ...props });

/** 区切りの線。Row の中では縦線になる。 */
export const Divider: Component<ViewProps> = (props) =>
	view("ruvo-divider", { "aria-hidden": true, ...props });

/** 子を同じ場所に重ねる。大きさは中身から決まらないので、CSS か親で指定する。 */
export const Stack: Component<ViewProps> = (props) => view("ruvo-stack", props);

export type GridProps = ViewProps & {
	/** 列の数か、`grid-template-columns` の値。数は同じ幅の列になる。 */
	columns?: number | string;
};

/** 列の指定を `style` の前に足す。後に書いた `style` の指定が勝つ。 */
function withColumns(columns: number | string, style: Style | undefined): Style {
	const template = typeof columns === "number" ? `repeat(${columns}, minmax(0, 1fr))` : columns;

	if (typeof style === "string") {
		return `grid-template-columns: ${template}; ${style}`;
	}

	return { gridTemplateColumns: template, ...style };
}

/** 子を格子に並べる。 */
export const Grid: Component<GridProps> = (props) => {
	const { columns, style, ...rest } = props;

	if (columns === undefined) {
		return view("ruvo-grid", { ...rest, style });
	}

	if (typeof columns === "number" && !(Number.isInteger(columns) && columns > 0)) {
		throw new Error("ruvo: Grid の columns には 1 以上の整数か文字列を指定してください");
	}

	return view("ruvo-grid", { ...rest, style: withColumns(columns, style) });
};

export type ListProps<T> = Omit<ElementProps["view"], "children"> & {
	items: readonly T[];
	/** 表示する1行分を作る。 */
	renderItem: (item: T, index: number) => Child;
	/** 行を見分ける値。省略すると位置で見分ける。 */
	keyOf?: (item: T, index: number) => Key;
};

/** 項目を縦に並べる。すべての行を作るので、件数が多いときは `VirtualList` を使う。 */
export function List<T>(props: ListProps<T>): VNode {
	const { items, renderItem, keyOf, ...rest } = props;
	const rows = items.map((item, index) => {
		const key = keyOf ? keyOf(item, index) : index;

		return jsx("view", { class: "ruvo-list-row", children: renderItem(item, index) }, key);
	});

	return view("ruvo-list", { ...rest, children: rows });
}
