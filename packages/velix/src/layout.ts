// 仕様書12章のレイアウト部品。View にクラスを付けて組み合わせるだけにする。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { jsx } from "velix/jsx-runtime";
import type { Component, ElementProps, VNode } from "velix/jsx-runtime";

type ViewProps = ElementProps["view"];

/** 既定のクラスをアプリのクラスの前に付けて View を作る。 */
function view(name: string, props: ViewProps): VNode {
	const { class: given, className, ...rest } = props;
	const names = [name, className ?? given].filter(Boolean).join(" ");

	return jsx("view", { ...rest, class: names });
}

/** 子を横に並べる。 */
export const Row: Component<ViewProps> = (props) => view("velix-row", props);

/** 子を縦に並べる。 */
export const Column: Component<ViewProps> = (props) => view("velix-column", props);

/** 中身が収まらないときにスクロールする。`horizontal` で横向きにする。 */
export const ScrollView: Component<ViewProps & { horizontal?: boolean }> = (props) => {
	const { horizontal, ...rest } = props;

	return view(horizontal ? "velix-scroll-view velix-horizontal" : "velix-scroll-view", rest);
};

export type Edge = "top" | "right" | "bottom" | "left";

export type SafeAreaViewProps = ViewProps & {
	/** 避ける辺。省略すると4辺すべて。 */
	edges?: readonly Edge[];
};

/**
 * 切り欠き、ステータスバー、ホームバー、キーボードを自動で避けて中身を置く。
 * 幅は Engine が画面の状態から決めるので、回転や大きさの変化にも追従する。
 */
export const SafeAreaView: Component<SafeAreaViewProps> = (props) => {
	const { edges = ["top", "right", "bottom", "left"], ...rest } = props;
	const sides = edges.map((edge) => `velix-safe-${edge}`);

	return view(["velix-safe-area", ...sides].join(" "), rest);
};

/** 広い画面で中身の幅を抑えて中央に置く。 */
export const Container: Component<ViewProps> = (props) => view("velix-container", props);

/** 並びの残りの空間を埋める。 */
export const Spacer: Component<ViewProps> = (props) =>
	view("velix-spacer", { "aria-hidden": true, ...props });

/** 区切りの線。Row の中では縦線になる。 */
export const Divider: Component<ViewProps> = (props) =>
	view("velix-divider", { "aria-hidden": true, ...props });

/** 子を同じ場所に重ねる。大きさは中身から決まらないので、CSS か親で指定する。 */
export const Stack: Component<ViewProps> = (props) => view("velix-stack", props);
