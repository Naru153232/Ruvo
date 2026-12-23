// 図形、文字、画像を座標で置く Canvas。描く処理は Engine にあり、ここでは命令を送るだけにする。
import { jsx } from "velix/jsx-runtime";
import type { Component, ElementProps } from "velix/jsx-runtime";

type Common = {
	/** 0 から 1。省略すると 1。 */
	opacity?: number;
};

type Outline = {
	/** CSS の書き方の色。`stroke` もなければ、要素の文字の色で塗る。 */
	fill?: string;
	stroke?: string;
	/** 線の太さ。省略すると 1。線は辺の中央に引く。 */
	lineWidth?: number;
};

/** 四角形。`radius` で角を丸める。 */
export type CanvasRect = Common & Outline & {
	type: "rect";
	x: number;
	y: number;
	width: number;
	height: number;
	radius?: number;
};

/** 円。`x` と `y` は中心。 */
export type CanvasCircle = Common & Outline & {
	type: "circle";
	x: number;
	y: number;
	radius: number;
};

/** 2 点を結ぶ線。`cap` を `"round"` にすると、端を丸める。 */
export type CanvasLine = Common & {
	type: "line";
	x1: number;
	y1: number;
	x2: number;
	y2: number;
	stroke?: string;
	lineWidth?: number;
	cap?: "butt" | "round";
};

/** 文字。`y` は 1 行目の上端。`x` に合わせる側を `align` で選ぶ。改行は `\n`。 */
export type CanvasText = Common & {
	type: "text";
	x: number;
	y: number;
	text: string;
	fill?: string;
	/** 省略すると、要素の `font-size`。 */
	size?: number;
	/** 100 から 900。省略すると、要素の `font-weight`。 */
	weight?: number;
	align?: "start" | "center" | "end";
};

/** 画像。指定した大きさいっぱいに伸ばす。`src` には import した画像を渡せる。 */
export type CanvasImage = Common & {
	type: "image";
	src: string;
	x: number;
	y: number;
	width: number;
	height: number;
	radius?: number;
};

export type CanvasCommand = CanvasRect | CanvasCircle | CanvasLine | CanvasText | CanvasImage;

export type CanvasProps = Omit<ElementProps["view"], "children"> & {
	/** 描く順に並べた命令。後のものほど手前になる。 */
	commands: readonly CanvasCommand[];
};

/**
 * 図形、文字、画像を座標で置く。大きさは CSS で決め、省略すると 300 × 150。
 * 中の文字は支援技術に伝わらないため、内容は `aria-label` で伝える。
 */
export const Canvas: Component<CanvasProps> = (props) => {
	const { commands, ...rest } = props;
	const sources = new Set<string>();

	for (const command of commands) {
		if (command.type === "image") {
			sources.add(command.src);
		}
	}

	// 画像の読み込みと解放は、見えない image 要素に任せる。
	const images = [...sources].map((src) =>
		jsx("image", { src, style: "display: none", "aria-hidden": true }, src));

	return jsx("canvas", {
		role: rest["aria-label"] === undefined ? undefined : "img",
		...rest,
		commands: JSON.stringify(commands),
		children: images,
	});
};
