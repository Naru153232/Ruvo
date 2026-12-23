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
 * @property {boolean} isBackward キャレットが選択の始まりにあるか
 * @property {number} compositionStart 変換中の範囲の始まり。変換中でなければ -1
 * @property {number} compositionEnd 変換中の範囲の終わり。変換中でなければ -1
 */

/** Engine の TextInputKind の順に並べた inputmode。 */
const INPUT_MODES = ["text", "decimal", "email", "url", "tel", "search"];

/**
 * 変換中の文字列が占める範囲を求める。
 *
 * ブラウザは範囲を直接教えない。変換の開始位置にあるはずの文字列を確かめ、違えば
 * キャレットの手前を探す。Android は入力済みの単語をさかのぼって変換中に戻すため。
 *
 * @param {number} start 変換を始めた位置
 * @param {string} text 変換中の文字列
 * @param {string} value 値の全体
 * @param {number} caret 選択の終わり
 * @returns {[number, number]} 始まりと終わり。見つからなければ [-1, -1]
 */
export function compositionRange(start, text, value, caret) {
	const from = value.startsWith(text, start)
		? start
		: value.lastIndexOf(text, Math.max(caret - text.length, 0));
	return from < 0 ? [-1, -1] : [from, from + text.length];
}

/**
 * 値と選択範囲を、比べられる文字列にする。
 *
 * @param {string} value 値
 * @param {number} start 選択の始まり
 * @param {number} end 選択の終わり
 * @returns {string} 同じ状態なら同じになる文字列
 */
function describeState(value, start, end) {
	return `${start},${end},${value}`;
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
		/** Engine と最後に一致した値と選択範囲。どちらが先に変えたかを見分ける。 */
		this.synced = "";
		this.element = document.createElement("input");
		this.element.id = "velix-text-input";
		this.element.type = "text";
		this.element.autocomplete = "off";
		this.element.spellcheck = false;
		this.element.setAttribute("autocapitalize", "off");
		this.element.setAttribute("autocorrect", "off");
		this.element.tabIndex = -1;
		this.element.hidden = true;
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
		const { value } = this.element;
		const selectionStart = this.element.selectionStart ?? value.length;
		const selectionEnd = this.element.selectionEnd ?? value.length;
		const isBackward = this.element.selectionDirection === "backward";
		const [compositionStart, compositionEnd] = this.isComposing
			? compositionRange(this.compositionStart, this.compositionText, value, selectionEnd)
			: [-1, -1];
		this.synced = describeState(value, selectionStart, selectionEnd);
		this.handlers.onEdit({
			value,
			selectionStart,
			selectionEnd,
			isBackward,
			compositionStart,
			compositionEnd,
		});
	}

	/**
	 * キーボードを閉じる操作などで要素がフォーカスを失ったことを伝える。
	 *
	 * Engine の入力欄はフォーカスされたままなので、もう一度押せば `start` が呼ばれる。
	 */
	handleBlur() {
		if (this.isEditing) {
			this.isComposing = false;
			this.handlers.onBlur();
		}
	}

	/**
	 * 編集を始めるか、続いている編集に Engine の状態を反映する。
	 *
	 * iOS Safari は利用者の操作の処理中でないとキーボードを出さない。
	 * そのため、ポインター入力を Engine に渡した呼び出しの中で同期に呼ばれる必要がある。
	 *
	 * @param {string} value 値
	 * @param {number[]} numbers 選択の始まりと終わり、キャレットの x、y、幅、高さ、種類、隠すか
	 */
	start(value, numbers) {
		const [selectionStart, selectionEnd, x, y, width, height, kind, isSecure] = numbers;
		this.place(x, y, width, height);
		this.isEditing = true;
		this.element.hidden = false;
		// 変換中に値や種類を書き換えると、IME の変換が打ち切られる。
		if (this.isComposing) {
			return;
		}
		this.element.type = isSecure ? "password" : "text";
		this.element.inputMode = INPUT_MODES[kind] ?? "text";
		this.applyValue(value, selectionStart, selectionEnd);
		if (document.activeElement !== this.element) {
			this.element.focus({ preventScroll: true });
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
		this.synced = "";
		this.canvas.focus({ preventScroll: true });
		this.element.hidden = true;
		this.element.removeAttribute("aria-label");
	}

	/**
	 * 値と選択範囲を、Engine の側で変わったときだけ書き換える。
	 *
	 * 矢印キーによる選択の変化は遅れて通知される。その間に届いた Engine の古い状態で
	 * 書き換えると、利用者の操作が取り消されてしまう。
	 *
	 * @param {string} value 値
	 * @param {number} start 選択の始まり
	 * @param {number} end 選択の終わり
	 */
	applyValue(value, start, end) {
		const { element } = this;
		const state = describeState(value, start, end);
		if (state === this.synced) {
			return;
		}
		this.synced = state;
		if (element.value !== value) {
			element.value = value;
		}
		if (element.selectionStart !== start || element.selectionEnd !== end) {
			element.setSelectionRange(start, end);
		}
	}

	/**
	 * 変換候補がキャレットの近くに出るように要素を動かす。
	 *
	 * @param {number} x キャレットの左端
	 * @param {number} y キャレットの上端
	 * @param {number} width 幅
	 * @param {number} height 高さ
	 */
	place(x, y, width, height) {
		const { style } = this.element;
		style.left = `${x}px`;
		style.top = `${y}px`;
		style.width = `${Math.max(width, 1)}px`;
		style.height = `${Math.max(height, 1)}px`;
	}
}
