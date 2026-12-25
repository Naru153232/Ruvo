// JSX の属性を Engine へ送る値に変える。
import type { Pass, PropValue } from "velix/runtime";

// CSS の名前で持つ。`zIndex` と `z-index` のどちらの書き方も同じ扱いになる。
const UNITLESS = new Set([
	"animation-iteration-count",
	"aspect-ratio",
	"flex",
	"flex-grow",
	"flex-shrink",
	"fill-opacity",
	"flood-opacity",
	"font-weight",
	"grid-area",
	"grid-column",
	"grid-column-end",
	"grid-column-start",
	"grid-row",
	"grid-row-end",
	"grid-row-start",
	"line-height",
	"opacity",
	"order",
	"scale",
	"stop-opacity",
	"stroke-miterlimit",
	"stroke-opacity",
	"z-index",
]);

/** 簡略化した属性(仕様書14章)。`style` の宣言へ変えるので、そのままは送らない。 */
const SHORTHANDS = ["center", "gap", "padding", "size", "weight"];

const WEIGHTS: Record<string, number> = { medium: 500, semibold: 600 };

/** 属性値を Engine に送れる値にする。 */
function propValue(name: string, value: unknown): PropValue {
	if (value === null || value === undefined) {
		return null;
	}

	if (typeof value === "boolean" || typeof value === "number") {
		return name === "style" || name === "class" ? null : value;
	}

	if (name === "style" && typeof value === "object") {
		return Object.entries(value as Record<string, unknown>)
			.filter(([, v]) => v !== null && v !== undefined)
			.map(([k, v]) => {
				// 独自プロパティは大文字と小文字を区別し、単位も書いたとおりに送る。
				if (k.startsWith("--")) {
					return `${k}: ${v}`;
				}

				const css = k.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);

				return `${css}: ${typeof v === "number" && v !== 0 && !UNITLESS.has(css) ? `${v}px` : v}`;
			})
			.join("; ");
	}

	// npm の部品が渡す関数や ref は、Engine では使えない。
	if (typeof value === "function") {
		return null;
	}

	if (name === "dangerouslySetInnerHTML") {
		return String((value as { __html?: unknown }).__html ?? "");
	}

	return String(value);
}

/** JSX の `style` を CSS の宣言の文字列にする。なければ空文字列。 */
export function styleText(style: unknown): string {
	const text = propValue("style", style);

	return typeof text === "string" ? text : "";
}

/** Engine に送る属性かどうか。 */
const isProp = (name: string) =>
	name !== "children" && name !== "key" && name !== "ref" && name !== "className" &&
	!/^on[A-Z]/.test(name);

/** `className` は `class` の別名。 */
function withClass(props: Record<string, any>): Record<string, any> {
	return "className" in props ? { ...props, class: props.className ?? props.class } : props;
}

/**
 * 簡略化した属性を `style` の先頭へ足す。後の宣言が勝つので、優先順位は
 * CSS ファイル(`!important` を除く) < 簡略化した属性 < `style` になる。
 */
function withShorthand(props: Record<string, any>): Record<string, any> {
	if (!SHORTHANDS.some((name) => name in props)) {
		return props;
	}

	const { center, gap, padding, size, weight, style, ...rest } = props;
	const layout = propValue("style", {
		justifyContent: center ? "center" : null,
		alignItems: center ? "center" : null,
		textAlign: center ? "center" : null,
		gap,
		padding,
		fontSize: size,
		fontWeight: WEIGHTS[weight] ?? weight,
	});
	const merged = [layout, propValue("style", style)].filter(Boolean).join("; ");

	return merged ? { ...rest, style: merged } : rest;
}

/** 変わった属性の op を出す。 */
export function diffProps(
	pass: Pass,
	id: number,
	previous: Record<string, any>,
	next: Record<string, any>,
): void {
	const before = withShorthand(withClass(previous));
	const after = withShorthand(withClass(next));

	for (const name of new Set([...Object.keys(before), ...Object.keys(after)])) {
		if (!isProp(name)) {
			continue;
		}

		const value = propValue(name, after[name]);

		if (value !== propValue(name, before[name])) {
			pass.ops.push(["prop", id, name, value]);
		}
	}
}
