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

/** ノッチやシステムバーを避けて中身を置く。 */
export const SafeArea: Component<ViewProps> = (props) => view("velix-safe-area", props);

/** 広い画面で中身の幅を抑えて中央に置く。 */
export const Container: Component<ViewProps> = (props) => view("velix-container", props);

/** 並びの残りの空間を埋める。 */
export const Spacer: Component<ViewProps> = (props) =>
	view("velix-spacer", { "aria-hidden": true, ...props });

/** 区切りの線。Row の中では縦線になる。 */
export const Divider: Component<ViewProps> = (props) =>
	view("velix-divider", { "aria-hidden": true, ...props });
