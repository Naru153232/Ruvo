// 仕様書12章のレイアウト部品。View にクラスを付けて組み合わせるだけにする。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { message } from "ruvo/messages";
import { jsx } from "ruvo/jsx-runtime";
import type {
	Child,
	Component,
	ElementProps,
	Key,
	ScrollEvent,
	Style,
	VNode,
} from "ruvo/jsx-runtime";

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

/** スクロールする部品(`ScrollView`、`VirtualList`、`RefreshView`)に共通の属性。 */
export type ScrollProps = {
	/** 指やホイールで動かせるようにする。省略すると `true`。`ref` の操作はいつでも動く。 */
	scrollEnabled?: boolean;
	/** スクロールバーを出す。省略すると `true`。 */
	showsHorizontalScrollIndicator?: boolean;
	showsVerticalScrollIndicator?: boolean;
	/** スクロールバーを出したままにする。 */
	persistentScrollbar?: boolean;
	/** スクロールバーの色。 */
	indicatorStyle?: "default" | "black" | "white";
	/** 端より先へ引けるようにする。省略すると `true`。引けるのは iOS、macOS、Android。 */
	bounces?: boolean;
	/** 中身が収まる向きにも引けるようにする。iOS、macOS、Android。 */
	alwaysBounceHorizontal?: boolean;
	alwaysBounceVertical?: boolean;
	/** `never` は引けなくする。`always` は中身が収まっても縦に引ける。iOS、macOS、Android。 */
	overScrollMode?: "auto" | "always" | "never";
	/** 慣性の弱まり方。数値は 1 ミリ秒ごとに残る速さの割合(0 より大きく 1 より小さい)。 */
	decelerationRate?: "normal" | "fast" | number;
	/** 枠の大きさごとに止める。 */
	pagingEnabled?: boolean;
	/** この間隔ごとに止める(px)。`pagingEnabled` より勝つ。 */
	snapToInterval?: number;
	/** これらの位置で止める(px)。`snapToInterval` より勝つ。 */
	snapToOffsets?: readonly number[];
	/** `snapToInterval` の位置を、枠のどこに合わせるか。 */
	snapToAlignment?: "start" | "center" | "end";
	/** `false` にすると、最初の位置より前では自由に止まる。 */
	snapToStart?: boolean;
	/** `false` にすると、最後の位置より後では自由に止まる。 */
	snapToEnd?: boolean;
	/** 1 回の操作で、隣の止まる位置までしか進まない。 */
	disableIntervalMomentum?: boolean;
	/** 指で動かし始めたら、キーボードを閉じる。 */
	keyboardDismissMode?: "none" | "on-drag";
	/** 指で動かし始めた。 */
	onScrollBeginDrag?: (event: ScrollEvent) => void;
	/** 指を離した。 */
	onScrollEndDrag?: (event: ScrollEvent) => void;
	/** 指を離した後の慣性が始まった。 */
	onMomentumScrollBegin?: (event: ScrollEvent) => void;
	/** 慣性が止まった。 */
	onMomentumScrollEnd?: (event: ScrollEvent) => void;
	/** 中身の大きさが決まったときと変わったときに呼ぶ。 */
	onContentSizeChange?: (width: number, height: number) => void;
	/** 中身の位置(px)。値を変えるたびに、その位置へ移る。 */
	contentOffset?: { x?: number; y?: number };
};

export type ScrollViewProps = ViewProps & ScrollProps & {
	/** 横に並べて横へスクロールする。 */
	horizontal?: boolean;
	/** 子をまとめる内側の枠の指定。 */
	contentContainerStyle?: Style;
	/** 中身が枠より小さいときに、中央に置く。 */
	centerContent?: boolean;
	/** この番号の子を、次の見出しに重ねられるまで上端に残す。 */
	stickyHeaderIndices?: readonly number[];
};

type ContentSizeEvent = { width: number; height: number; stopPropagation(): void };

/** `onContentSizeChange` と `contentOffset` を、Engine が読む属性に変える。 */
export function scrollAttributes(props: Record<string, any>): Record<string, any> {
	const { onContentSizeChange, contentOffset, ...rest } = props;

	if (onContentSizeChange) {
		rest["data-ruvo-content-size"] = true;
		rest.onContentSizeChange = (event: ContentSizeEvent) => {
			event.stopPropagation();
			onContentSizeChange(event.width, event.height);
		};
	}

	if (contentOffset) {
		rest.contentOffset = `${contentOffset.x ?? ""},${contentOffset.y ?? ""}`;
	}

	return rest;
}

/** 指定した番号の子を、上端に残る枠で包む。 */
function withSticky(children: Child, indices: readonly number[]): Child[] {
	const list = [children]
		.flat(Infinity as 1)
		.filter((child) => child !== null && child !== undefined && typeof child !== "boolean");

	return list.map((child, index) => {
		if (!indices.includes(index)) {
			return child;
		}

		const key = typeof child === "object" ? (child as VNode).key : null;

		return jsx("view", { class: "ruvo-sticky-header", children: child }, key ?? undefined);
	});
}

/** 中身が収まらないときにスクロールする。`horizontal` で横向きにする。 */
export const ScrollView: Component<ScrollViewProps> = (props) => {
	const { horizontal, contentContainerStyle, centerContent, stickyHeaderIndices, ...given } =
		props;
	const rest = scrollAttributes(given);

	if (stickyHeaderIndices?.length) {
		rest.children = withSticky(rest.children, stickyHeaderIndices);
	}

	// 内側の枠は、使うときだけ作る。
	if (contentContainerStyle !== undefined || centerContent) {
		rest.children = jsx("view", {
			class: centerContent ? "ruvo-scroll-content ruvo-center-content" : "ruvo-scroll-content",
			style: contentContainerStyle,
			children: rest.children,
		});
	}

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
		throw new Error(message("layout.columns"));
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
