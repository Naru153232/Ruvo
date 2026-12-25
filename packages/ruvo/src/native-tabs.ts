// iOS の OS 標準のタブバー (UITabBar) を使うタブ。iOS 26 以降は Liquid Glass になる。
// 使えない環境では、Ruvo が描くガラス風の BottomTabs にする。
// このモジュールを import したアプリだけに、タブバーの Swift を組み込む。
import { useViewport } from "ruvo/app";
import { BottomTabs, useBottomTabs } from "ruvo/bottom-tabs";
import type { BottomTabsProps } from "ruvo/bottom-tabs";
import { jsx } from "ruvo/jsx-runtime";
import type { Child, Component } from "ruvo/jsx-runtime";
import { nativeAvailable, nativeView } from "ruvo/native";

export type NativeBottomTabsProps = Omit<BottomTabsProps, "appearance" | "renderTab" | "renderBar"> & {
	/** 選んでいるタブの色。`#rrggbb` で指定する。 */
	tint?: string;
};

const SystemBar = nativeView("tabBar", ["select"]);

/** OS 標準のタブバーが使えるか。iOS の配布版だけで true になる。 */
export function isNativeTabBarAvailable(): boolean {
	return nativeAvailable("tabBar");
}

/** OS 標準のタブバーを、子の上に重ねて下に置く。 */
export const NativeBottomTabs: Component<NativeBottomTabsProps> = (props) => {
	const { items, value, onChange, tint, children, class: given, className, ...rest } = props;
	const viewport = useViewport();
	const { selected, press } = useBottomTabs(items, value, onChange);

	if (!isNativeTabBarAvailable()) {
		return jsx(BottomTabs, {
			...rest,
			class: className ?? given,
			items,
			value,
			onChange,
			appearance: "glass",
			children: children as Child,
		});
	}

	const names = ["ruvo-bottom-tabs", "ruvo-bottom-system", className ?? given];
	const content = jsx("view", { class: "ruvo-bottom-tabs-content", children: children as Child });
	const bar = viewport.keyboardHeight > 0 ? null : jsx(SystemBar, {
		// 部品の大きさは CSS で決まる。
		style: {
			position: "absolute",
			left: 0,
			right: 0,
			bottom: 0,
			height: "calc(49px + env(safe-area-inset-bottom))",
		},
		items: items.map((item) => ({
			value: item.value,
			label: item.label,
			icon: item.systemIcon ?? null,
			selectedIcon: item.selectedSystemIcon ?? null,
			badge: item.badge ? String(item.badge) : null,
		})),
		selected: selected ?? null,
		tint: tint ?? null,
		onSelect: (next: string) => press(next),
	});

	return jsx("view", {
		...rest,
		class: names.filter(Boolean).join(" "),
		children: [content, bar],
	});
};
