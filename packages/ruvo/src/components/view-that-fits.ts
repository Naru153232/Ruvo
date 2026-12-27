// 子のうち、枠に入る最初のものを見せる(ViewThatFits)。子を折り返さない大きさで順に置いて測る。
import { jsx } from "ruvo/jsx-runtime";
import type { Child, Component, ElementProps, LayoutEvent } from "ruvo/jsx-runtime";
import { useState } from "ruvo/state";

export type ViewThatFitsProps = ElementProps["view"] & {
	/** 収まるかを調べる向き。省略すると `horizontal`。`vertical` は枠の高さを指定して使う。 */
	axis?: "horizontal" | "vertical";
};

type Fit = {
	/** 枠の大きさ(調べる向き)。 */
	room: number;
	/** 測った子の大きさ。番号は子の順。枠の大きさによらないので、枠が変わっても残す。 */
	sizes: Record<number, number>;
	/** 測ったときの子の数。変わったら測り直す。 */
	count: number;
};

/** 子を一列にして、出さない値を除く。 */
function candidates(children: Child): Child[] {
	return [children].flat(Infinity as 1)
		.filter((child) => child !== null && child !== undefined && typeof child !== "boolean");
}

/** 大きさが分からないか、枠に入る最初の子の番号。どれも入らなければ最後。 */
export function pick(fit: Fit, count: number): number {
	for (let index = 0; index < count - 1; index++) {
		const size = fit.sizes[index];

		// 配置の端数で、ちょうどの子を外さない。
		if (size === undefined || fit.room <= 0 || size <= fit.room + 0.5) {
			return index;
		}
	}

	return count - 1;
}

/** 大きい順に子を書くと、枠に入る最初のものを見せる。 */
export const ViewThatFits: Component<ViewThatFitsProps> = (props) => {
	const { axis = "horizontal", children, onLayout, class: given, className, ...rest } = props;
	const [fit, setFit] = useState<Fit>({ room: 0, sizes: {}, count: 0 });
	const list = candidates(children);
	const known = fit.count === list.length ? fit : { ...fit, sizes: {}, count: list.length };
	const index = pick(known, list.length);
	const horizontal = axis === "horizontal";
	const last = index >= list.length - 1;

	return jsx("view", {
		...rest,
		class: [`ruvo-fits ruvo-fits-${axis}`, className ?? given].filter(Boolean).join(" "),
		onLayout: (event: LayoutEvent) => {
			const room = horizontal ? event.width : event.height;

			setFit((now) => (now.room === room ? now : { ...now, room }));
			onLayout?.(event);
		},
		children: jsx("view", {
			// 最後の子は、ほかに替えがないので枠に合わせて縮める。
			class: last ? "ruvo-fits-item ruvo-fits-last" : "ruvo-fits-item",
			onLayout: (event: LayoutEvent) => {
				const size = horizontal ? event.width : event.height;

				setFit((now) => {
					const sizes = now.count === list.length ? now.sizes : {};

					return sizes[index] === size
						? now
						: { room: now.room, count: list.length, sizes: { ...sizes, [index]: size } };
				});
			},
			children: list[index],
		}, index),
	});
};
