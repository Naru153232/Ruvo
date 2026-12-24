// velix/refresh。上端より下へ引いて離すと更新する、縦スクロールの部品。
import { jsx } from "velix/jsx-runtime";
import type { Component, ElementProps } from "velix/jsx-runtime";
import { Spinner } from "velix/controls";
import { builtinLabel } from "velix/locale";

export type RefreshViewProps = ElementProps["view"] & {
	/** 更新中。上に進行中の表示を出し、次の依頼は受け付けない。 */
	refreshing: boolean;
	onRefresh: () => void;
};

/** `ScrollView` に、引いて更新する操作を足す。 */
export const RefreshView: Component<RefreshViewProps> = (props) => {
	const { refreshing, onRefresh, children, class: given, className, ...rest } = props;
	const names = ["velix-scroll-view", className ?? given].filter(Boolean).join(" ");

	return jsx("view", {
		...rest,
		class: names,
		onRefresh: () => {
			if (!refreshing) {
				onRefresh();
			}
		},
		children: jsx("view", {
			class: "velix-refresh-content",
			children: [
				refreshing ? jsx(Spinner, { "aria-label": builtinLabel("refreshing") }) : null,
				children,
			],
		}),
	});
};
