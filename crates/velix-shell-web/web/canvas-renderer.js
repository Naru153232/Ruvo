/**
 * Engine の描画命令を Canvas 2D で描く。文字はブラウザのフォントで描く。
 *
 * 主な機能
 * - 図形、影、文字、画像の描画
 * - クリップ、変形、まとめた半透明
 * - 色とフォントの指定の再利用
 *
 * メソッドの引数の並びは Rust 側の src/ffi.rs と一致させること。
 */

const MAX_CACHED_COLORS = 1024;

/**
 * Canvas 2D の描画対象。`shadow*` は変形の影響を受けないため、影だけ手で倍率を掛ける。
 *
 * @typedef {CanvasRenderingContext2D} Context
 */

/** 1 つの canvas に 1 画面分の命令を描く。 */
export class CanvasRenderer {
	/**
	 * 描画先を準備する。
	 *
	 * @param {HTMLCanvasElement} canvas 描画面
	 */
	constructor(canvas) {
		this.canvas = canvas;
		/** @type {Context} */
		this.context = createContext(canvas, false);
		/** @type {Context[]} 半透明のまとまりの外側の描画対象。 */
		this.parents = [];
		/** @type {Context[]} 使い回す中間の描画対象。 */
		this.layers = [];
		/** @type {Map<number, string>} */
		this.colors = new Map();
	}

	/**
	 * 描画面の大きさを変える。中身は消えるので、呼んだ側が続けて描き直す。
	 *
	 * @param {number} width 物理ピクセルの幅
	 * @param {number} height 物理ピクセルの高さ
	 */
	resize(width, height) {
		if (this.canvas.width !== width || this.canvas.height !== height) {
			this.canvas.width = width;
			this.canvas.height = height;
			this.layers = [];
		}
	}

	/** 作り直せるキャッシュを捨てる。 */
	trim() {
		this.layers = [];
		this.colors.clear();
	}

	/**
	 * 1 画面分の描画を始める。前回の途中で失敗していても、最初の状態に戻す。
	 *
	 * @param {number} scale 論理ピクセルあたりの物理ピクセル
	 * @param {number} background 背景色
	 */
	begin(scale, background) {
		this.context = this.parents[0] ?? this.context;
		this.parents = [];
		const { context, canvas } = this;

		// reset() は古い Safari にないため、大きさの代入で状態のスタックごと初期化する。
		if (context.reset) {
			context.reset();
		} else {
			canvas.width = canvas.width;
		}

		context.fillStyle = "#fff";
		context.fillRect(0, 0, canvas.width, canvas.height);
		context.fillStyle = this.color(background);
		context.fillRect(0, 0, canvas.width, canvas.height);
		context.setTransform(scale, 0, 0, scale, 0, 0);
	}

	/**
	 * 0xRRGGBBAA を CSS の色に直す。
	 *
	 * @param {number} packed 詰めた色。符号付きで届くことがある
	 * @returns {string} CSS の色
	 */
	color(packed) {
		let css = this.colors.get(packed);

		if (css === undefined) {
			if (this.colors.size >= MAX_CACHED_COLORS) {
				this.colors.clear();
			}

			css = `#${(packed >>> 0).toString(16).padStart(8, "0")}`;
			this.colors.set(packed, css);
		}

		return css;
	}

	/**
	 * 角丸の四角形を今のパスに加える。
	 *
	 * @param {Float32Array} shape x、y、幅、高さ、左上から時計回りの半径
	 */
	addShape(shape) {
		const [x, y, width, height, ...radii] = shape;

		if (radii.every((radius) => radius === 0)) {
			this.context.rect(x, y, width, height);
		} else {
			this.context.roundRect(x, y, width, height, radii);
		}
	}

	/**
	 * 図形を 1 色で塗る。
	 *
	 * @param {Float32Array} shape 図形
	 * @param {number} color 色
	 */
	fill(shape, color) {
		this.context.beginPath();
		this.addShape(shape);
		this.context.fillStyle = this.color(color);
		this.context.fill();
	}

	/**
	 * 図形を線形グラデーションで塗る。
	 *
	 * @param {Float32Array} shape 図形
	 * @param {Float32Array} line 始点と終点
	 * @param {Float32Array} offsets 色の位置
	 * @param {Uint32Array} colors 色
	 */
	fillGradient(shape, line, offsets, colors) {
		const [fromX, fromY, toX, toY] = line;
		const gradient = this.context.createLinearGradient(fromX, fromY, toX, toY);

		offsets.forEach((offset, index) => {
			gradient.addColorStop(Math.min(Math.max(offset, 0), 1), this.color(colors[index]));
		});
		this.context.beginPath();
		this.addShape(shape);
		this.context.fillStyle = gradient;
		this.context.fill();
	}

	/**
	 * 2 つの図形の間を塗る。
	 *
	 * @param {Float32Array} outer 外側
	 * @param {Float32Array} inner 内側
	 * @param {number} color 色
	 */
	ring(outer, inner, color) {
		this.context.beginPath();
		this.addShape(outer);
		this.addShape(inner);
		this.context.fillStyle = this.color(color);
		this.context.fill("evenodd");
	}

	/**
	 * 四角形を塗る。
	 *
	 * @param {Float32Array} points 4 点の座標
	 * @param {number} color 色
	 */
	quad(points, color) {
		const { context } = this;

		context.beginPath();
		context.moveTo(points[0], points[1]);
		context.lineTo(points[2], points[3]);
		context.lineTo(points[4], points[5]);
		context.lineTo(points[6], points[7]);
		context.closePath();
		context.fillStyle = this.color(color);
		context.fill();
	}

	/**
	 * 影だけを描く。図形本体は描画面の外に置き、影を本来の位置へずらす。
	 *
	 * @param {Float32Array} shape 影の形
	 * @param {number} blur CSS のぼかし
	 * @param {number} color 色
	 * @param {Float32Array | null} cutout 描かない部分
	 */
	shadow(shape, blur, color, cutout) {
		const { context, canvas } = this;

		context.save();

		if (cutout) {
			this.clipOutside(cutout);
		}

		const matrix = context.getTransform();
		// 回転や拡大のかかった図形も確実に外へ出る距離。
		const reach = (Math.abs(shape[2]) + Math.abs(shape[3]) + blur * 2) * matrixScale(matrix);
		const distance = Math.ceil(canvas.width + Math.abs(matrix.e) + reach * 2);

		context.shadowBlur = blur * matrixScale(matrix);
		context.shadowColor = this.color(color);
		context.shadowOffsetX = distance;
		matrix.e -= distance;
		context.setTransform(matrix);
		context.beginPath();
		this.addShape(shape);
		// 影の濃さは図形の不透明度にも比例するため、不透明で塗る。
		context.fillStyle = "#000";
		context.fill();
		context.restore();
	}

	/**
	 * 図形の外側だけを描けるようにする。
	 *
	 * @param {Float32Array} shape 除く部分
	 */
	clipOutside(shape) {
		const { context } = this;
		const matrix = context.getTransform();

		context.beginPath();
		this.addShape(shape);
		context.setTransform(1, 0, 0, 1, 0, 0);
		context.rect(0, 0, this.canvas.width, this.canvas.height);
		context.clip("evenodd");
		context.setTransform(matrix);
	}

	/**
	 * 1 行の文字を描く。
	 *
	 * @param {string} text 文字列
	 * @param {string} font CSS の font
	 * @param {number} x 基線の左端
	 * @param {number} y 基線
	 * @param {number} color 色
	 * @param {number} letterSpacing 字間
	 */
	text(text, font, x, y, color, letterSpacing) {
		const { context } = this;

		context.font = font;
		context.letterSpacing = `${letterSpacing}px`;
		context.fillStyle = this.color(color);
		context.fillText(text, x, y);
	}

	/**
	 * 画像を描く。
	 *
	 * @param {CanvasImageSource} image 画像
	 * @param {Float32Array} rect 合わせる矩形
	 * @param {Float32Array} clip 描く範囲
	 */
	image(image, rect, clip) {
		const { context } = this;

		context.save();
		context.beginPath();
		this.addShape(clip);
		context.clip();
		context.drawImage(image, rect[0], rect[1], rect[2], rect[3]);
		context.restore();
	}

	/**
	 * 描く範囲を図形の内側に限る。`pop` で戻す。
	 *
	 * @param {Float32Array} shape 範囲
	 */
	pushClip(shape) {
		this.context.save();
		this.context.beginPath();
		this.addShape(shape);
		this.context.clip();
	}

	/**
	 * 変形を重ねる。`pop` で戻す。
	 *
	 * @param {Float32Array} matrix CSS の matrix() と同じ並び
	 */
	pushTransform(matrix) {
		const [a, b, c, d, e, f] = matrix;

		this.context.save();
		this.context.transform(a, b, c, d, e, f);
	}

	/** 直前のクリップまたは変形を取り消す。 */
	pop() {
		this.context.restore();
	}

	/**
	 * 以降の描画を別の描画対象にまとめる。`popOpacity` で重ねる。
	 *
	 * @param {number} opacity 不透明度
	 */
	pushOpacity(opacity) {
		const parent = this.context;

		// 重ねるときの濃さは、外側の描画対象の状態として覚えさせる。
		parent.save();
		parent.globalAlpha = opacity;
		const layer = this.layers.pop() ?? this.createLayer();

		layer.save();
		layer.setTransform(1, 0, 0, 1, 0, 0);
		layer.clearRect(0, 0, layer.canvas.width, layer.canvas.height);
		layer.setTransform(parent.getTransform());
		this.parents.push(parent);
		this.context = layer;
	}

	/** まとめた描画を外側に重ねる。外側のクリップはここで効く。 */
	popOpacity() {
		const parent = this.parents.pop();

		if (!parent) {
			return;
		}

		const layer = this.context;

		parent.setTransform(1, 0, 0, 1, 0, 0);
		parent.drawImage(layer.canvas, 0, 0);
		parent.restore();
		layer.restore();
		this.layers.push(layer);
		this.context = parent;
	}

	/**
	 * 描画面と同じ大きさの中間の描画対象を作る。
	 *
	 * @returns {Context} 描画対象
	 */
	createLayer() {
		const canvas = document.createElement("canvas");

		canvas.width = this.canvas.width;
		canvas.height = this.canvas.height;
		return createContext(canvas, true);
	}
}

/**
 * Canvas 2D の描画対象を得る。
 *
 * @param {HTMLCanvasElement} canvas 対象
 * @param {boolean} alpha 透明な部分を持つか
 * @returns {Context} 描画対象
 */
function createContext(canvas, alpha) {
	const context = canvas.getContext("2d", { alpha });

	if (!context) {
		throw new Error("このブラウザでは Canvas 2D を使えません");
	}

	return context;
}

/**
 * 変形の平均の拡大率を求める。
 *
 * @param {DOMMatrix} matrix 変形
 * @returns {number} 拡大率
 */
function matrixScale(matrix) {
	return Math.sqrt(Math.abs(matrix.a * matrix.d - matrix.b * matrix.c));
}
