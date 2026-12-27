// 見出しと説明を持つ Liquid Glass の板。iOS と macOS は OS の部品にし、ほかは GlassView で描く。
// この部品を使うアプリだけに、板の Swift を組み込む。
import { withParts } from "ruvo/jsx-runtime";
import type { Parts } from "ruvo/jsx-runtime";
import { jsx } from "ruvo/jsx-runtime";
import type { Component, ElementProps } from "ruvo/jsx-runtime";
import { GlassView } from "ruvo/layout";
import { nativeAvailable, nativeView } from "ruvo/native";

export type GlassPanelProps = Omit<ElementProps["view"], "children" | "onPress"> & {
	title?: string;
	subtitle?: string;
	/** 背景がより透けるガラスにする。 */
	clear?: boolean;
	/** ガラスに付ける色。`#rrggbb` で指定する。 */
	tint?: string;
	/** 角の丸み。省略すると 24。 */
	radius?: number;
	/** 触れている間にガラスを反応させる。省略すると `false`。 */
	interactive?: boolean;
	/** 板を押したとき。 */
	onTap?: () => void;
} & Parts<"title" | "subtitle">;

const SystemPanel = nativeView("glassPanel", ["tap"]);

/** `#rrggbb` を透ける色にする。ほかの形は指定なしにする。 */
function translucent(color: string | undefined): string | undefined {
	if (!color || !/^#[0-9a-fA-F]{6}$/.test(color)) {
		return undefined;
	}

	const value = Number.parseInt(color.slice(1), 16);

	return `rgba(${value >> 16}, ${(value >> 8) & 255}, ${value & 255}, 0.35)`;
}

/** 見出しと説明を持つガラスの板。大きさは CSS で変える。 */
export const GlassPanel: Component<GlassPanelProps> = (props) => {
	const {
		title, subtitle, clear, tint, radius = 24, interactive, onTap, class: given, className, ...rest
	} = props;
	const name = ["ruvo-glass-panel", className ?? given].filter(Boolean).join(" ");

	if (nativeAvailable("glassPanel")) {
		return jsx("view", {
			...rest,
			class: name,
			children: jsx(SystemPanel, {
				style: { flex: 1, alignSelf: "stretch" },
				title: title ?? null,
				subtitle: subtitle ?? null,
				clear: clear === true,
				tint: tint ?? null,
				radius,
				interactive: interactive === true,
				onTap: () => onTap?.(),
			}),
		});
	}

	return jsx(GlassView, {
		role: onTap ? "button" : undefined,
		...rest,
		class: name,
		variant: clear ? "clear" : "regular",
		tint: translucent(tint),
		borderRadius: radius,
		interactive,
		onPress: onTap,
		children: [
			title ? jsx("text", { class: "ruvo-glass-panel-title", children: title }) : null,
			subtitle ? jsx("text", { class: "ruvo-glass-panel-subtitle", children: subtitle }) : null,
		],
	});
};

withParts(GlassPanel, {
	title: "ruvo-glass-panel-title",
	subtitle: "ruvo-glass-panel-subtitle",
});
