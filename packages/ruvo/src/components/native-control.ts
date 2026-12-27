// OS の操作部品を使うための、部品どうしで共通の処理。アプリは直接使わない。
// 部品は Ruvo が描く形も一緒に作る。OS の部品がない環境や、ほかのものに隠れる間はそれを見せる。
import type { Style } from "ruvo/jsx-runtime";
import { host } from "ruvo/operation";

/** ホストが持つ部品の名前。Rust の `ControlKind` と合わせる。 */
export type ControlKind =
	| "switch" | "checkbox" | "radio" | "slider" | "progress" | "spinner"
	| "segments" | "stepper" | "pages";

/** 部品に渡す今の値。 */
export type ControlSpec = {
	value?: number;
	items?: readonly string[];
	atMin?: boolean;
	atMax?: boolean;
	disabled?: boolean;
	tint?: string;
	track?: string;
	thumb?: string;
};

/** 利用者の操作。`value` は `phase` が `"change"` のときだけある。 */
export type ControlEvent = { phase: "start" | "change" | "end"; value?: number };

/** `false` で、OS の部品があっても Ruvo が描く。 */
export type NativeChoice = { native?: boolean };

type Support = { width: number; height: number; options: readonly string[] };

/** 要素に付ける属性。 */
export type ControlProps = {
	"data-control": string;
	onControl?: (event: ControlEvent) => void;
};

/** ホストが、この種類と指定に対応する部品を持つかを調べる。 */
function support(kind: ControlKind, spec: ControlSpec): Support | undefined {
	const found: Support | undefined = host()?.hostInfo?.controls?.[kind];
	const needs: string[] = (["tint", "track", "thumb"] as const)
		.filter((name) => spec[name] !== undefined);

	if (kind === "progress" && spec.value === undefined) {
		needs.push("indeterminate");
	}

	return needs.every((name) => found?.options.includes(name)) ? found : undefined;
}

/**
 * OS の部品で見せる要素の属性と、標準の大きさの変数を返す。使わないときは undefined。
 * 大きさは変数で渡すので、アプリの CSS で変えられる。
 */
export function nativeControl(
	native: boolean | undefined,
	kind: ControlKind,
	spec: ControlSpec,
	onControl?: (event: ControlEvent) => void,
): { props: ControlProps; size: Record<string, string> } | undefined {
	const found = native === false ? undefined : support(kind, spec);

	if (!found) {
		return undefined;
	}

	const size: Record<string, string> = {};

	if (found.width > 0) {
		size["--ruvo-control-width"] = `${found.width}px`;
	}

	if (found.height > 0) {
		size["--ruvo-control-height"] = `${found.height}px`;
	}

	return { props: { "data-control": JSON.stringify({ kind, ...spec }), onControl }, size };
}

/** 宣言がなければ `style` を省く。 */
export function ownStyle(style: Record<string, string>): Style | undefined {
	return Object.keys(style).length === 0 ? undefined : style;
}
