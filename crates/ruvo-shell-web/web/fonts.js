/**
 * フォントの指定を番号で管理し、文字の幅と高さを計測する。
 *
 * 主な機能
 * - CSS の font 文字列と番号の対応
 * - アプリのフォントの登録と差し替え
 * - 文字列の幅の計測
 * - 行の高さの元になる ascent と descent の計測
 */

/** フォントの一覧と、計測用の描画対象。 */
export class Fonts {
	/**
	 * 計測用の描画対象を作る。画面には出さない。
	 *
	 * @param {() => void} onLoad 登録したフォントの準備が、後から終わったときの通知先
	 */
	constructor(onLoad) {
		this.onLoad = onLoad;
		/** @type {Map<string, FontFace>} 名前、太さ、傾きごとの、使っているフォント。 */
		this.faces = new Map();
		const context = document.createElement("canvas").getContext("2d");

		if (!context) {
			throw new Error((navigator.language.startsWith("ja") ? "このブラウザでは Canvas 2D を使えません" : "Canvas 2D is not available in this browser"));
		}

		this.context = context;
		/** @type {string[]} */
		this.list = [];
	}

	/**
	 * フォントの指定を登録する。同じ指定を二度登録しないのは Rust 側の役割。
	 *
	 * @param {string} font CSS の font
	 * @returns {number} 番号
	 */
	register(font) {
		return this.list.push(font) - 1;
	}

	/**
	 * フォントファイルを使えるようにする。同じ名前、太さ、傾きのものは置き換える。
	 *
	 * @param {string} family 書体の名前
	 * @param {string} weight 太さ、またはその範囲
	 * @param {boolean} isItalic 斜体か
	 * @param {Uint8Array<ArrayBuffer>} bytes ファイルの中身
	 * @returns {boolean} 読めないことがすぐに分かったら false
	 */
	add(family, weight, isItalic, bytes) {
		const style = isItalic ? "italic" : "normal";
		// 名前は CSS の文字列ではなく、そのままの文字として扱われる。引用符を付けてはいけない。
		const face = new FontFace(family, bytes, { weight, style });

		if (face.status === "error") {
			face.loaded.catch((error) => {
				console.error((navigator.language.startsWith("ja") ? `フォントを読み込めません: ${family}: ${error}` : `Cannot load the font: ${family}: ${error}`));
			});
			return false;
		}

		const key = JSON.stringify([family, weight, style]);
		const old = this.faces.get(key);

		if (old) {
			document.fonts.delete(old);
		}

		document.fonts.add(face);
		this.faces.set(key, face);

		// すぐに使えるかはブラウザによる。後から準備が終わったら測り直す。
		if (face.status !== "loaded") {
			face.load().then(this.onLoad, (error) => {
				console.error((navigator.language.startsWith("ja") ? `フォントを読み込めません: ${family}: ${error}` : `Cannot load the font: ${family}: ${error}`));
			});
		}

		return true;
	}

	/**
	 * 文字列の幅を測る。
	 *
	 * @param {number} id フォントの番号
	 * @param {string} text 文字列
	 * @param {number} letterSpacing 字間
	 * @returns {number} 幅
	 */
	width(id, text, letterSpacing) {
		this.context.font = this.list[id];
		this.context.letterSpacing = `${letterSpacing}px`;
		return this.context.measureText(text).width;
	}

	/**
	 * フォントの基線より上の高さを返す。
	 *
	 * @param {number} id フォントの番号
	 * @returns {number} 高さ
	 */
	ascent(id) {
		this.context.font = this.list[id];
		return this.context.measureText("x").fontBoundingBoxAscent;
	}

	/**
	 * フォントの基線より下の深さを返す。
	 *
	 * @param {number} id フォントの番号
	 * @returns {number} 深さ
	 */
	descent(id) {
		this.context.font = this.list[id];
		return this.context.measureText("x").fontBoundingBoxDescent;
	}
}
