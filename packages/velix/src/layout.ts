// 仕様書12章のレイアウト部品。View にクラスを付けて組み合わせるだけにする。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { jsx } from "velix/jsx-runtime";
import type { Child, Component, ElementProps, Key, Style, VNode } from "velix/jsx-runtime";

type ViewProps = ElementProps["view"];

/** 既定のクラスをアプリのクラスの前に付けて View を作る。 */
function view(name: string, props: ViewProps): VNode {
	const { class: given, className, ...rest } = props;
	const names = [name, className ?? given].filter(Boolean).join(" ");

	return jsx("view", { ...rest, class: names });
}

/** 子を横に並べる。 */
export const Row: Component<ViewProps> = (props) => view("velix-row", props);

/** 子を縦に並べる。 */
export const Column: Component<ViewProps> = (props) => view("velix-column", props);

/** 中身が収まらないときにスクロールする。`horizontal` で横向きにする。 */
export const ScrollView: Component<ViewProps & { horizontal?: boolean }> = (props) => {
	const { horizontal, ...rest } = props;

	return view(horizontal ? "velix-scroll-view velix-horizontal" : "velix-scroll-view", rest);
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
	const sides = edges.map((edge) => `velix-safe-${edge}`);

	return view(["velix-safe-area", ...sides].join(" "), rest);
};

/** 広い画面で中身の幅を抑えて中央に置く。 */
export const Container: Component<ViewProps> = (props) => view("velix-container", props);

/** 並びの残りの空間を埋める。 */
export const Spacer: Component<ViewProps> = (props) =>
	view("velix-spacer", { "aria-hidden": true, ...props });

/** 区切りの線。Row の中では縦線になる。 */
export const Divider: Component<ViewProps> = (props) =>
	view("velix-divider", { "aria-hidden": true, ...props });

/** 子を同じ場所に重ねる。大きさは中身から決まらないので、CSS か親で指定する。 */
export const Stack: Component<ViewProps> = (props) => view("velix-stack", props);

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
		return view("velix-grid", { ...rest, style });
	}

	if (typeof columns === "number" && !(Number.isInteger(columns) && columns > 0)) {
		throw new Error("velix: Grid の columns には 1 以上の整数か文字列を指定してください");
	}

	return view("velix-grid", { ...rest, style: withColumns(columns, style) });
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

		return jsx("view", { class: "velix-list-row", children: renderItem(item, index) }, key);
	});

	return view("velix-list", { ...rest, children: rows });
}
