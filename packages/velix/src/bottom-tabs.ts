// 画面下のタブ。iOS と Android の見た目に合わせ、Router のタブと連携する。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { useViewport } from "velix/app";
import { Platform } from "velix/environment";
import { jsx } from "velix/jsx-runtime";
import type { Child, Component, ElementProps, VNode } from "velix/jsx-runtime";
import { router } from "velix/router";

export type BottomTabItem = {
	/** Router と連携するときはタブの開始パス。`value` を指定するときは好きな値。 */
	value: string;
	label: string;
	/** `import` した画像。 */
	icon?: string;
	/** 選んでいる間の画像。省略すると `icon` を使う。 */
	selectedIcon?: string;
	/** 0 と空文字は表示しない。 */
	badge?: number | string;
};

export type BottomTabsProps = ElementProps["view"] & {
	items: readonly BottomTabItem[];
	/** 省略すると Router の表示中のタブに従う。 */
	value?: string;
	onChange?: (value: string) => void;
};

/** 100 以上は省略して表示する。 */
function badgeText(badge: number | string | undefined): string {
	if (typeof badge === "number") {
		return badge > 99 ? "99+" : badge > 0 ? String(badge) : "";
	}

	return badge ?? "";
}

/** タブを 1 つ作る。 */
function tab(item: BottomTabItem, selected: boolean, press: () => void): VNode {
	const source = (selected ? item.selectedIcon : undefined) ?? item.icon;
	const badge = badgeText(item.badge);
	const indicator = jsx("view", {
		class: "velix-bottom-indicator",
		children: [
			source
				? jsx("image", { class: "velix-bottom-icon", src: source, "aria-hidden": true })
				: null,
			badge ? jsx("text", { class: "velix-bottom-badge", children: badge }) : null,
		],
	});

	return jsx("button", {
		class: selected ? "velix-bottom-tab velix-checked" : "velix-bottom-tab",
		role: "tab",
		"aria-selected": selected,
		"aria-label": badge ? `${item.label} ${badge}` : item.label,
		onPress: press,
		children: [indicator, jsx("text", { children: item.label })],
	}, item.value);
}

/** 子の下にタブバーを置く。キーボードの表示中はバーを隠す。 */
export const BottomTabs: Component<BottomTabsProps> = (props) => {
	const { items, value, onChange, children, class: given, className, ...rest } = props;
	const viewport = useViewport();
	const selected = value ?? router.tab;

	/** 選び直したときは、そのタブの最初の画面に戻る。 */
	const press = (next: string): void => {
		if (value === undefined) {
			if (next === router.tab) {
				router.popToTop();
			} else {
				router.select(next as `/${string}`);
			}
		}

		onChange?.(next);
	};

	const names = ["velix-bottom-tabs", `velix-bottom-${Platform.name}`, className ?? given];
	const content = jsx("view", { class: "velix-bottom-tabs-content", children: children as Child });
	const bar = viewport.keyboardHeight > 0 ? null : jsx("view", {
		class: "velix-bottom-bar",
		role: "tablist",
		children: items.map((item) => tab(item, item.value === selected, () => press(item.value))),
	});

	return jsx("view", {
		...rest,
		class: names.filter(Boolean).join(" "),
		children: [content, bar],
	});
};
