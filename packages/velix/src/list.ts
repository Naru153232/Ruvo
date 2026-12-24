// 仕様書12章の VirtualList。見えている行だけを作り、スクロールに合わせて入れ替える。
// 行の大きさは固定するか、表示した行から順に Engine の通知で確定する。
import { useViewport } from "velix/app";
import { jsx } from "velix/jsx-runtime";
import type { Child, ElementProps, Key, ScrollEvent, VNode } from "velix/jsx-runtime";
import { useEffect, useState } from "velix/state";

export type VirtualListProps<T> = Omit<ElementProps["view"], "children"> & {
	items: readonly T[];
	/** 表示する1行分を作る。 */
	renderItem: (item: T, index: number) => Child;
	/** 行を見分ける値。省略すると位置で見分ける。 */
	keyOf?: (item: T, index: number) => Key;
	/**
	 * すべての行で同じ大きさ(px)。縦は高さ、横は幅。
	 * 省略すると行ごとの大きさを中身に合わせる。
	 */
	itemSize?: number;
	/** `itemSize` を省略したときの、まだ表示していない行の見積もり(px)。省略すると 44。 */
	estimatedItemSize?: number;
	/** 横に並べて横へスクロールする。 */
	horizontal?: boolean;
	/** 一覧の高さと幅(px)。省略すると CSS か親で決め、画面に収まる分の行を作る。 */
	height?: number;
	width?: number;
	/** 見える範囲の前後に余分に作る行の数。省略すると 4。 */
	overscan?: number;
};

type MeasureEvent = { width: number; height: number; stopPropagation(): void };

/**
 * 長い一覧を表示する。画面の外へ出た行は破棄するので、残したい値は行の外の state に持つ。
 * 行の間隔は `gap` ではなく行の中身に含める。
 */
export function VirtualList<T>(props: VirtualListProps<T>): VNode {
	const {
		items,
		renderItem,
		keyOf,
		itemSize,
		estimatedItemSize = 44,
		horizontal = false,
		height,
		width,
		overscan = 4,
		class: given,
		className,
		style,
		onScroll,
		...rest
	} = props;
	const estimate = itemSize ?? estimatedItemSize;

	if (!Number.isFinite(estimate) || estimate <= 0) {
		throw new Error("velix: VirtualList の行の大きさには 0 より大きい数を指定してください");
	}

	const viewport = useViewport();
	const [scrolled, setScrolled] = useState(0);
	// 確定した大きさは行の key ごとに覚える。変わったら描き直す。
	const [sizes] = useState(() => new Map<Key, number>());
	const [, setMeasured] = useState(0);

	const count = items.length;
	const extent = horizontal ? (width ?? viewport.width) : (height ?? viewport.height);

	/** 行を見分ける値。 */
	const keyAt = (index: number): Key => (keyOf ? keyOf(items[index] as T, index) : index);

	/** 確定した大きさ。まだなければ見積もり。 */
	const sizeAt = (index: number): number => itemSize ?? sizes.get(keyAt(index)) ?? estimate;

	/** `from` 以上 `to` 未満の行の大きさの合計。 */
	const span = (from: number, to: number): number => {
		if (itemSize !== undefined) {
			return (to - from) * itemSize;
		}

		let total = 0;

		for (let index = from; index < to; index++) {
			total += sizeAt(index);
		}

		return total;
	};

	/** `from` から `step` の向きに、見える範囲を覆う行の数。端で1行はみ出す分を足す。 */
	const covering = (from: number, step: 1 | -1): number => {
		let rows = 0;
		let covered = 0;

		for (let index = from; index >= 0 && index < count && covered < extent; index += step) {
			covered += sizeAt(index);
			rows++;
		}

		return rows + 1;
	};

	// 件数が減ると Engine はスクロールを戻すが通知しないので、ここでも範囲に収める。
	const first = Math.min(scrolled, Math.max(count - covering(count - 1, -1), 0));
	const extra = Math.max(Math.floor(overscan), 0);
	const start = Math.max(first - extra, 0);
	// 先頭の行は大部分が画面の外にあり得るので、次の行から数える。
	const end = Math.min(first + 1 + covering(first + 1, 1) + extra, count);

	// 件数が減ったときだけ、収めた位置を覚え直す。件数が戻ったときに離れた行を作らない。
	// 画面の大きさから見積もった位置は実際より手前になり得るので、ほかの変化では覚えない。
	const [last] = useState(() => ({ count }));

	useEffect(() => {
		const shrunk = count < last.count;

		last.count = count;

		if (shrunk && first !== scrolled) {
			setScrolled(first);
		}
	}, [count]);

	/** スクロール位置にある行の番号。 */
	const indexAt = (offset: number): number => {
		if (itemSize !== undefined) {
			return Math.max(Math.floor(offset / itemSize), 0);
		}

		let index = 0;
		let bottom = 0;

		while (index < count - 1 && bottom + sizeAt(index) <= offset) {
			bottom += sizeAt(index);
			index++;
		}

		return index;
	};

	/** 主な向きの大きさを style にする。 */
	const along = (size: number) => (horizontal ? { width: size } : { height: size });
	const rows: VNode[] = [];

	for (let index = start; index < end; index++) {
		const key = keyAt(index);
		// 固定の大きさでは中身を切り取り、そうでなければ Engine に大きさを知らせてもらう。
		const sizing = itemSize === undefined
			? {
				"data-velix-measure": true,
				onMeasure: (event: MeasureEvent) => {
					const size = horizontal ? event.width : event.height;

					event.stopPropagation();

					if (sizes.get(key) !== size) {
						sizes.set(key, size);
						setMeasured((version) => version + 1);
					}
				},
			}
			: { style: { ...along(itemSize), overflow: "hidden" } };
		const row = jsx(
			"view",
			{
				class: "velix-virtual-list-row",
				...sizing,
				// 行の中のスクロールは、一覧の位置として扱わない。
				onScroll: (event: ScrollEvent) => event.stopPropagation(),
				children: renderItem(items[index] as T, index),
			},
			key,
		);

		rows.push(row);
	}

	// 作らない行の分を前後の余白にして、スクロールできる量を全件分に保つ。
	const before = jsx("view", { "aria-hidden": true, style: along(span(0, start)) });
	const after = jsx("view", { "aria-hidden": true, style: along(span(end, count)) });

	const names = [
		"velix-scroll-view velix-virtual-list",
		horizontal ? "velix-horizontal" : undefined,
		className ?? given,
	]
		.filter(Boolean)
		.join(" ");
	let sized = style;

	if (height !== undefined || width !== undefined) {
		const box = {
			...(height === undefined ? {} : { height }),
			...(width === undefined ? {} : { width }),
		};
		const text = Object.entries(box)
			.map(([name, value]) => `${name}: ${value}px;`)
			.join(" ");

		sized = typeof style === "string" ? `${text} ${style}` : { ...box, ...style };
	}

	return jsx("view", {
		...rest,
		class: names,
		style: sized,
		// 行の大きさが確定して位置がずれないように、Engine に基準の行を保たせる。
		"data-velix-anchor": itemSize === undefined ? (horizontal ? "x" : "y") : null,
		onScroll: (event: ScrollEvent) => {
			// 行が変わらない間は同じ値になり、描き直さない。
			setScrolled(indexAt(horizontal ? event.left : event.top));
			onScroll?.(event);
		},
		children: [before, rows, after],
	});
}
