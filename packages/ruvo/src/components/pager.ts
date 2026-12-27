// 横に払ってめくるページ。今のページはアプリが持ち、払った結果だけを知らせる。
import { PageControl } from "ruvo/choice-controls";
import { jsx } from "ruvo/jsx-runtime";
import type {
	Child, Component, ElementHandle, ElementProps, LayoutEvent, ScrollEvent,
} from "ruvo/jsx-runtime";
import { ScrollView } from "ruvo/layout";
import { useEffect, useRef, useState } from "ruvo/state";

export type PagerProps = ElementProps["view"] & {
	/** 今のページ。0 から数える。 */
	index: number;
	/** 利用者がめくったページを受け取る。 */
	onChange?: (index: number) => void;
	/** 下にページの点を出す。 */
	indicator?: boolean;
	/** 今のページの点の色。 */
	indicatorColor?: string;
	/** `false` で、指ではめくれなくする。 */
	swipeEnabled?: boolean;
};

/** 子の一つずつを、枠と同じ幅のページにする。 */
export const Pager: Component<PagerProps> = (props) => {
	const {
		index, onChange, indicator, indicatorColor, swipeEnabled = true, children, class: given,
		className, ...rest
	} = props;
	const pages = ([children] as Child[])
		.flat(Infinity as 1)
		.filter((child) => child !== null && child !== undefined && typeof child !== "boolean");
	const [width, setWidth] = useState(0);
	const scroller = useRef<ElementHandle | null>(null);
	/** 最後に見せたページ。自分で動かした分を、もう一度動かさない。 */
	const seen = useRef(-1);

	useEffect(() => {
		if (width > 0 && seen.current !== index) {
			// 最初に出すときは、動きを付けずにそのページから始める。
			scroller.current?.scrollTo({ x: index * width, animated: seen.current >= 0 });
			seen.current = index;
		}
	}, [index, width]);

	/** 止まった位置のページを知らせる。 */
	const settle = (event: ScrollEvent): void => {
		const next = Math.min(Math.max(Math.round(event.left / width), 0), pages.length - 1);

		if (width > 0 && next !== seen.current) {
			seen.current = next;
			onChange?.(next);
		}
	};

	return jsx("view", {
		...rest,
		class: ["ruvo-pager", className ?? given].filter(Boolean).join(" "),
		children: [
			jsx(ScrollView, {
				ref: scroller,
				class: "ruvo-pager-pages",
				horizontal: true,
				pagingEnabled: true,
				disableIntervalMomentum: true,
				scrollEnabled: swipeEnabled,
				showsHorizontalScrollIndicator: false,
				onLayout: (event: LayoutEvent) => {
					// 幅が変わったら、同じページの新しい位置へ動かし直す。
					if (event.width !== width) {
						seen.current = -1;
						setWidth(event.width);
					}
				},
				onMomentumScrollEnd: settle,
				onScrollEndDrag: settle,
				children: pages.map((page, at) => jsx("view", {
					class: "ruvo-page",
					style: { width: width > 0 ? `${width}px` : "100%" },
					// 見えていないページは読み上げない。
					"aria-hidden": at !== index,
					children: page,
				}, at)),
			}),
			indicator
				? jsx(PageControl, { count: pages.length, index, onChange, color: indicatorColor })
				: null,
		],
	});
};
