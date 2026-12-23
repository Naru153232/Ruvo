/**
 * キー入力を Engine に渡す。文字の入力は text-input.js が扱う。
 *
 * 主な機能
 * - キーの押下と解放
 * - IME が処理中のキーの除外
 * - ブラウザのショートカットの維持
 */

const SHIFT = 1;
const CTRL = 2;
const ALT = 4;
const META = 8;
/** IME が処理したキーの keyCode。isComposing より先に届くブラウザがある。 */
const IME_KEY_CODE = 229;

/**
 * 修飾キーを 1 つの数にまとめる。
 *
 * @param {KeyboardEvent | MouseEvent} event 元のイベント
 * @returns {number} 押されている修飾キーのビット和
 */
export function modifierBits(event) {
	return (
		(event.shiftKey ? SHIFT : 0) |
		(event.ctrlKey ? CTRL : 0) |
		(event.altKey ? ALT : 0) |
		(event.metaKey ? META : 0)
	);
}

/**
 * キー入力を監視する。
 *
 * @param {(event: KeyboardEvent, isDown: boolean) => boolean} onKey 通知先。処理したら true を返す
 */
export function watchKeyboard(onKey) {
	/**
	 * Engine が処理したキーだけ、ブラウザの既定の動作を止める。
	 *
	 * @param {KeyboardEvent} event 元のイベント
	 */
	const handleKey = (event) => {
		if (event.isComposing || event.keyCode === IME_KEY_CODE) {
			return;
		}

		if (onKey(event, event.type === "keydown")) {
			event.preventDefault();
		}
	};

	window.addEventListener("keydown", handleKey);
	window.addEventListener("keyup", handleKey);
}
