/**
 * 画像の読み込みと保持を担当する。
 *
 * 主な機能
 * - 読み込みとデコード、結果の通知
 * - 使わなくなった画像の解放
 */

/** Engine が付けた番号で画像を持つ。 */
export class Images {
	/**
	 * 通知先を決める。
	 *
	 * @param {(id: number, width: number, height: number, error: string) => void} onLoad
	 *     読み込みの結果。失敗したら error に理由が入る
	 */
	constructor(onLoad) {
		this.onLoad = onLoad;
		/** @type {Map<number, HTMLImageElement>} */
		this.loaded = new Map();
		/** @type {Set<number>} 読み込み中に解放されたものを捨てるために使う。 */
		this.pending = new Set();
	}

	/**
	 * 読み込みを始める。相対パスはページの場所を基準にする。
	 *
	 * @param {number} id 番号
	 * @param {string} source 画像の場所
	 */
	async load(id, source) {
		this.pending.add(id);
		const image = new Image();
		let error = "";
		try {
			image.src = source;
			await image.decode();
		} catch {
			error = `画像を読み込めません: ${source}`;
		}
		if (!this.pending.delete(id)) {
			return;
		}
		if (!error) {
			this.loaded.set(id, image);
		}
		this.onLoad(id, image.naturalWidth, image.naturalHeight, error);
	}

	/**
	 * 読み込み済みの画像を返す。
	 *
	 * @param {number} id 番号
	 * @returns {HTMLImageElement | undefined} なければ undefined
	 */
	get(id) {
		return this.loaded.get(id);
	}

	/**
	 * 画像を手放す。読み込み中なら結果を捨てる。
	 *
	 * @param {number} id 番号
	 */
	release(id) {
		this.pending.delete(id);
		this.loaded.delete(id);
	}
}
