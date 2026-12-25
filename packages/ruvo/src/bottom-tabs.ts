// 画面下のタブ。iOS と Android の見た目に合わせ、Router のタブと連携する。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { useViewport } from "ruvo/app";
import { Platform } from "ruvo/environment";
import { jsx } from "ruvo/jsx-runtime";
import type { Child, Component, ElementProps, VNode } from "ruvo/jsx-runtime";
import { declareTabs, router } from "ruvo/router";
import { useLayoutEffect, useState } from "ruvo/state";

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
	/** SF Symbols の名前。`NativeBottomTabs` の iOS のタブだけが使う。 */
	systemIcon?: string;
	/** 選んでいる間の SF Symbols の名前。省略すると `systemIcon` を使う。 */
	selectedSystemIcon?: string;
};

/** 自分で作るタブやバーに渡す状態。 */
export type BottomTabState = {
	selected: boolean;
	press: () => void;
};

export type BottomTabsProps = ElementProps["view"] & {
	items: readonly BottomTabItem[];
	/** 省略すると Router の表示中のタブに従う。 */
	value?: string;
	onChange?: (value: string) => void;
	/** `glass` は、中身の上に浮かぶ半透明のバーにする。省略すると `standard`。 */
	appearance?: "standard" | "glass";
	/** タブ 1 つの中身を自分で作る。押下、選択の状態、読み上げは BottomTabs が持つ。 */
	renderTab?: (item: BottomTabItem, state: BottomTabState) => Child;
	/** バー全体を自分で作る。`states` は `items` と同じ順。 */
	renderBar?: (items: readonly BottomTabItem[], states: readonly BottomTabState[]) => Child;
};

/** 100 以上は省略して表示する。 */
function badgeText(badge: number | string | undefined): string {
	if (typeof badge === "number") {
		return badge > 99 ? "99+" : badge > 0 ? String(badge) : "";
	}

	return badge ?? "";
}

/** タブを 1 つ作る。 */
function tab(item: BottomTabItem, state: BottomTabState, custom?: BottomTabsProps["renderTab"]): VNode {
	const { selected, press } = state;
	const source = (selected ? item.selectedIcon : undefined) ?? item.icon;
	const badge = badgeText(item.badge);
	const indicator = jsx("view", {
		class: "ruvo-bottom-indicator",
		children: [
			source
				? jsx("image", { class: "ruvo-bottom-icon", src: source, "aria-hidden": true })
				: null,
			badge ? jsx("text", { class: "ruvo-bottom-badge", children: badge }) : null,
		],
	});

	return jsx("button", {
		class: selected ? "ruvo-bottom-tab ruvo-checked" : "ruvo-bottom-tab",
		role: "tab",
		"aria-selected": selected,
		"aria-label": badge ? `${item.label} ${badge}` : item.label,
		onPress: press,
		children: custom ? custom(item, state) : [indicator, jsx("text", { children: item.label })],
	}, item.value);
}

/** 選んでいるタブと、押したときの処理を作る。`NativeBottomTabs` と共有する。 */
export function useBottomTabs(
	items: readonly BottomTabItem[],
	value: string | undefined, onChange: ((value: string) => void) | undefined,
): { selected: string | undefined; press: (next: string) => void } {
	const selected = value ?? router.tab;
	const [paths] = useState<string[]>(() => []);

	// 起動時のリンクは Router が結び付くときに届く。それは子の処理で先に動くので、描く間に知らせる。
	paths.splice(0, paths.length, ...(value === undefined ? items.map((item) => item.value) : []));

	const forget = declareTabs(paths);

	useLayoutEffect(() => () => forget(), []);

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

	return { selected, press };
}

/** 子の下にタブバーを置く。キーボードの表示中はバーを隠す。 */
export const BottomTabs: Component<BottomTabsProps> = (props) => {
	const {
		items, value, onChange, appearance = "standard", renderTab, renderBar,
		children, class: given, className, ...rest
	} = props;
	const viewport = useViewport();
	const { selected, press } = useBottomTabs(items, value, onChange);
	const states = items.map((item) => ({
		selected: item.value === selected,
		press: () => press(item.value),
	}));
	const names = [
		"ruvo-bottom-tabs",
		`ruvo-bottom-${Platform.name}`,
		appearance === "glass" ? "ruvo-bottom-glass" : "",
		className ?? given,
	];
	const content = jsx("view", { class: "ruvo-bottom-tabs-content", children: children as Child });
	let bar: VNode | null = null;

	if (viewport.keyboardHeight <= 0) {
		bar = renderBar
			? jsx("view", { class: "ruvo-bottom-custom", children: renderBar(items, states) })
			: jsx("view", {
				class: "ruvo-bottom-bar",
				role: "tablist",
				children: items.map((item, index) => tab(item, states[index]!, renderTab)),
			});
	}

	return jsx("view", {
		...rest,
		class: names.filter(Boolean).join(" "),
		children: [content, bar],
	});
};
