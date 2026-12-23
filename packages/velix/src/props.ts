// JSX の属性を Engine へ送る値に変える。
import type { Pass, PropValue } from "velix/runtime";

const UNITLESS = new Set([
	"animationIterationCount",
	"aspectRatio",
	"flex",
	"flexGrow",
	"flexShrink",
	"fontWeight",
	"lineHeight",
	"opacity",
	"order",
	"zIndex",
]);

/** 属性値を Engine に送れる値にする。 */
function propValue(name: string, value: unknown): PropValue {
	if (value === null || value === undefined) return null;
	if (typeof value === "boolean" || typeof value === "number")
		return name === "style" || name === "class" ? null : value;
	if (name === "style" && typeof value === "object") {
		return Object.entries(value as Record<string, unknown>)
			.filter(([, v]) => v !== null && v !== undefined)
			.map(([k, v]) => {
				// 独自プロパティは大文字と小文字を区別し、単位も書いたとおりに送る。
				if (k.startsWith("--")) {
					return `${k}: ${v}`;
				}

				const css = k.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
				return `${css}: ${typeof v === "number" && v !== 0 && !UNITLESS.has(k) ? `${v}px` : v}`;
			})
			.join("; ");
	}
	return String(value);
}

/** Engine に送る属性かどうか。 */
const isProp = (name: string) =>
	name !== "children" && name !== "key" && name !== "className" && !/^on[A-Z]/.test(name);

/** `className` は `class` の別名。 */
function withClass(props: Record<string, any>): Record<string, any> {
	return "className" in props ? { ...props, class: props.className ?? props.class } : props;
}

/** 変わった属性の op を出す。 */
export function diffProps(
	pass: Pass,
	id: number,
	previous: Record<string, any>,
	next: Record<string, any>,
): void {
	const before = withClass(previous);
	const after = withClass(next);
	for (const name of new Set([...Object.keys(before), ...Object.keys(after)])) {
		if (!isProp(name)) continue;
		const value = propValue(name, after[name]);
		if (value !== propValue(name, before[name])) pass.ops.push(["prop", id, name, value]);
	}
}
