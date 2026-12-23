/**
 * IME を含む文字入力を、見えない input 要素を通して受け取る。
 *
 * canvas は IME の入力先になれない。Engine の input がフォーカスされている間だけ要素を
 * 同じ位置に重ね、値と選択範囲を双方向にそろえる。
 *
 * 主な機能
 * - 変換中の文字列、確定、選択範囲の通知
 * - 変換候補とソフトウェアキーボードを出す位置の調整
 * - アプリ側での値の変更の反映
 */

/**
 * @typedef {object} TextEdit 位置は UTF-16 の単位
 * @property {string} value 変換中の文字を含む全体の値
 * @property {number} selectionStart 選択の始まり
 * @property {number} selectionEnd 選択の終わり
 * @property {number} compositionStart 変換中の範囲の始まり。変換中でなければ -1
 * @property {number} compositionEnd 変換中の範囲の終わり。変換中でなければ -1
 */

/**
 * @typedef {object} EditTarget Engine が編集させたい input の状態
 * @property {string} value 値
 * @property {number} selectionStart 選択の始まり
 * @property {number} selectionEnd 選択の終わり
 * @property {{ x: number, y: number, width: number, height: number }} caret キャレットの矩形
 */

/**
 * 変換中の文字列が占める範囲を求める。
 *
 * ブラウザは範囲を直接教えない。変換の開始位置と、変換中の文字列の長さから計算する。
 *
 * @param {number} start 変換を始めた位置
 * @param {string} text 変換中の文字列
 * @param {number} length 値全体の長さ
 * @returns {[number, number]} 始まりと終わり
 */
export function compositionRange(start, text, length) {
	const from = Math.min(start, length);
	return [from, Math.min(from + text.length, length)];
}

/** 見えない input 要素と Engine の編集状態をつなぐ。 */
export class TextInput {
	/**
	 * 要素を作り、監視を始める。
	 *
	 * @param {HTMLCanvasElement} canvas 編集していないときにフォーカスを戻す描画面
	 * @param {{ onEdit: (edit: TextEdit) => void, onBlur: () => void }} handlers 通知先
	 */
	constructor(canvas, handlers) {
		this.canvas = canvas;
		this.handlers = handlers;
		this.isEditing = false;
		this.isComposing = false;
		this.compositionStart = 0;
		this.compositionText = "";
		this.element = document.createElement("input");
		this.element.id = "velix-text-input";
		this.element.type = "text";
		this.element.autocomplete = "off";
		this.element.spellcheck = false;
		this.element.setAttribute("autocapitalize", "off");
		this.element.setAttribute("autocorrect", "off");
		this.element.tabIndex = -1;
		document.body.append(this.element);
		this.listen();
	}

	/** 要素のイベントを監視する。 */
	listen() {
		const { element } = this;
		element.addEventListener("compositionstart", () => {
			this.isComposing = true;
			this.compositionStart = element.selectionStart ?? 0;
			this.compositionText = "";
		});
		element.addEventListener("compositionupdate", (event) => {
			this.compositionText = event.data;
		});
		element.addEventListener("compositionend", () => {
			this.isComposing = false;
			// Safari は input の後に compositionend を出すので、確定をここでも伝える。
			this.notify();
		});
		element.addEventListener("input", () => this.notify());
		element.addEventListener("blur", () => this.handleBlur());
		// 矢印キーやショートカットによる選択の変化は input を伴わない。
		document.addEventListener("selectionchange", () => {
			if (this.isEditing && !this.isComposing && document.activeElement === element) {
				this.notify();
			}
		});
	}

	/** 現在の値と選択範囲を Engine に伝える。 */
	notify() {
		if (!this.isEditing) {
			return;
		}
		const { value, selectionStart, selectionEnd } = this.element;
		const [compositionStart, compositionEnd] = this.isComposing
			? compositionRange(this.compositionStart, this.compositionText, value.length)
			: [-1, -1];
		this.handlers.onEdit({
			value,
			selectionStart: selectionStart ?? value.length,
			selectionEnd: selectionEnd ?? value.length,
			compositionStart,
			compositionEnd,
		});
	}

	/** キーボードを閉じる操作などで要素がフォーカスを失ったことを伝える。 */
	handleBlur() {
		// 別のタブやアプリへ移っただけなら、戻ったときに編集を続けられるよう保つ。
		if (this.isEditing && document.hasFocus()) {
			this.isEditing = false;
			this.handlers.onBlur();
		}
	}

	/**
	 * Engine の編集状態を要素に反映する。
	 *
	 * iOS Safari は利用者の操作の処理中でないとキーボードを出さない。
	 * そのため、ポインター入力を Engine に渡した直後に同期で呼ぶこと。
	 *
	 * @param {EditTarget | null} target 編集する input。なければ null
	 */
	sync(target) {
		if (!target) {
			this.stop();
			return;
		}
		this.place(target.caret);
		const starts = !this.isEditing;
		this.isEditing = true;
		if (starts || document.activeElement !== this.element) {
			this.element.focus({ preventScroll: true });
		}
		// 変換中に値を書き換えると、IME の変換が打ち切られる。
		if (!this.isComposing) {
			this.applyValue(target);
		}
	}

	/** 編集を終え、フォーカスを描画面に戻す。 */
	stop() {
		if (!this.isEditing) {
			return;
		}
		this.isEditing = false;
		this.isComposing = false;
		this.element.value = "";
		this.canvas.focus({ preventScroll: true });
	}

	/**
	 * 値と選択範囲を、異なるときだけ書き換える。
	 *
	 * @param {EditTarget} target 反映する状態
	 */
	applyValue({ value, selectionStart, selectionEnd }) {
		const { element } = this;
		if (element.value !== value) {
			element.value = value;
		}
		if (element.selectionStart !== selectionStart || element.selectionEnd !== selectionEnd) {
			element.setSelectionRange(selectionStart, selectionEnd);
		}
	}

	/**
	 * 変換候補がキャレットの近くに出るように要素を動かす。
	 *
	 * @param {EditTarget["caret"]} caret 描画面の座標でのキャレットの矩形
	 */
	place({ x, y, width, height }) {
		const { style } = this.element;
		style.left = `${x}px`;
		style.top = `${y}px`;
		style.width = `${Math.max(width, 1)}px`;
		style.height = `${Math.max(height, 1)}px`;
	}
}
