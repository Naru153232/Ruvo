// 仕様書12章の VirtualList。見えている行だけを作り、スクロールに合わせて入れ替える。
// 行の高さは固定にする。Engine から要素の大きさを受け取らず、位置を計算だけで決めるため。
import { useViewport } from "velix/app";
import { jsx } from "velix/jsx-runtime";
import type { Child, ElementProps, Key, ScrollEvent, VNode } from "velix/jsx-runtime";
import { useEffect, useState } from "velix/state";

export type VirtualListProps<T> = Omit<ElementProps["view"], "children"> & {
	items: readonly T[];
	/** 1行の高さ(px)。すべての行で同じで、0 より大きい値。 */
	itemHeight: number;
	/** 表示する1行分を作る。 */
	renderItem: (item: T, index: number) => Child;
	/** 行を見分ける値。省略すると位置で見分ける。 */
	keyOf?: (item: T, index: number) => Key;
	/**
	 * 一覧の高さ(px)。省略すると大きさは CSS か親で決め、
	 * 画面の高さに収まる行を作る。
	 */
	height?: number;
	/** 見える範囲の前後に余分に作る行の数。省略すると 4。 */
	overscan?: number;
};

/**
 * 長い一覧を表示する。画面の外へ出た行は破棄するので、残したい値は行の外の state に持つ。
 * 行の間隔は `gap` ではなく `itemHeight` に含める。
 */
export function VirtualList<T>(props: VirtualListProps<T>): VNode {
	const {
		items,
		itemHeight,
		renderItem,
		keyOf,
		height,
		overscan = 4,
		class: given,
		className,
		style,
		onScroll,
		...rest
	} = props;

	if (!Number.isFinite(itemHeight) || itemHeight <= 0) {
		throw new Error("velix: VirtualList の itemHeight には 0 より大きい数を指定してください");
	}

	const viewport = useViewport();
	const [scrolled, setScrolled] = useState(0);

	const shown = Math.ceil((height ?? viewport.height) / itemHeight) + 1;
	// 件数が減ると Engine はスクロールを戻すが通知しないので、ここでも範囲に収める。
	const first = Math.min(scrolled, Math.max(items.length - shown, 0));
	const extra = Math.max(Math.floor(overscan), 0);
	const start = Math.max(first - extra, 0);
	const end = Math.min(first + shown + extra, items.length);

	// 件数が減ったときだけ、収めた位置を覚え直す。件数が戻ったときに離れた行を作らない。
	// 画面の大きさから見積もった位置は実際より手前になり得るので、ほかの変化では覚えない。
	const [last] = useState(() => ({ count: items.length }));

	useEffect(() => {
		const shrunk = items.length < last.count;

		last.count = items.length;

		if (shrunk && first !== scrolled) {
			setScrolled(first);
		}
	}, [items.length]);

	const rows: VNode[] = [];

	for (let index = start; index < end; index++) {
		const item = items[index] as T;
		const key = keyOf ? keyOf(item, index) : index;
		const row = jsx(
			"view",
			{
				class: "velix-virtual-list-row",
				style: { height: itemHeight, overflow: "hidden" },
				// 行の中のスクロールは、一覧の位置として扱わない。
				onScroll: (event: ScrollEvent) => event.stopPropagation(),
				children: renderItem(item, index),
			},
			key,
		);

		rows.push(row);
	}

	// 作らない行の分を前後の余白にして、スクロールできる量を全件分に保つ。
	const before = jsx("view", { "aria-hidden": true, style: { height: start * itemHeight } });
	const after = jsx("view", {
		"aria-hidden": true,
		style: { height: (items.length - end) * itemHeight },
	});

	const names = ["velix-scroll-view velix-virtual-list", className ?? given]
		.filter(Boolean)
		.join(" ");
	let sized = style;

	if (height !== undefined) {
		sized = typeof style === "string"
			? `height: ${height}px; ${style}`
			: { height, ...style };
	}

	return jsx("view", {
		...rest,
		class: names,
		style: sized,
		onScroll: (event: ScrollEvent) => {
			// 行が変わらない間は同じ値になり、描き直さない。
			setScrolled(Math.max(Math.floor(event.top / itemHeight), 0));
			onScroll?.(event);
		},
		children: [before, rows, after],
	});
}
