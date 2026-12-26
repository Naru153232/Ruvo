// ruvo/refresh。上端より下へ引いて離すと更新する、縦スクロールの部品。
import { jsx } from "ruvo/jsx-runtime";
import type { Component, ElementProps } from "ruvo/jsx-runtime";
import { Spinner } from "ruvo/controls";
import { builtinLabel } from "ruvo/locale";
import { scrollAttributes } from "ruvo/layout";
import type { ScrollProps } from "ruvo/layout";

export type RefreshViewProps = ElementProps["view"] & ScrollProps & {
	/** 更新中。上に進行中の表示を出し、次の依頼は受け付けない。 */
	refreshing: boolean;
	onRefresh: () => void;
};

/** `ScrollView` に、引いて更新する操作を足す。 */
export const RefreshView: Component<RefreshViewProps> = (props) => {
	const { refreshing, onRefresh, children, class: given, className, ...rest } = props;
	const names = ["ruvo-scroll-view", className ?? given].filter(Boolean).join(" ");

	return jsx("view", {
		// 中身が収まっていても、引いて更新できるようにする。
		alwaysBounceVertical: true,
		...scrollAttributes(rest),
		class: names,
		onRefresh: () => {
			if (!refreshing) {
				onRefresh();
			}
		},
		children: jsx("view", {
			class: "ruvo-refresh-content",
			children: [
				refreshing ? jsx(Spinner, { "aria-label": builtinLabel("refreshing") }) : null,
				children,
			],
		}),
	});
};
