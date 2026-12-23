/**
 * ソフトウェアキーボードと IME への通知を担当する。
 *
 * 主な機能
 * - キーボードの種類の指定と、出し入れ
 * - IME に伝える選択範囲と変換中の範囲
 */
package dev.velix.shell;

import android.content.Context;
import android.os.Build;
import android.text.InputType;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

/** 編集中の欄の種類と、IME とのやり取り。 */
final class Keyboard {
	/** 欄の種類に重なる印。src/output.rs と同じ値にする。 */
	private static final int SECURE = 1 << 8;
	private static final int MULTILINE = 1 << 9;

	private final VelixView view;
	private final InputMethodManager manager;

	/** 編集中の欄の種類。編集中でなければ -1。 */
	private int kind = -1;

	private VelixInputConnection connection;

	/** ビューを受け取って作る。 */
	Keyboard(VelixView view) {
		this.view = view;
		Context context = view.getContext();

		manager = (InputMethodManager) context.getSystemService(Context.INPUT_METHOD_SERVICE);
	}

	/** 編集中の欄があるかを返す。 */
	boolean isEditing() {
		return kind != -1;
	}

	/** IME の接続を作る。編集中でなければ null。 */
	InputConnection connect(EditorInfo info) {
		if (connection != null) {
			// キーボードの切り替えなどで、変換の途中のまま新しい IME に代わることがある。
			connection.retire();
			connection = null;
			Native.finishComposing(view.hostId());
			view.post(view::flush);
		}

		if (!isEditing()) {
			return null;
		}

		info.inputType = inputType();
		info.imeOptions =
				EditorInfo.IME_FLAG_NO_FULLSCREEN
						| EditorInfo.IME_FLAG_NO_EXTRACT_UI
						| imeAction();
		int[] ranges = new int[4];
		String text = Native.text(view.hostId(), ranges);

		if (text != null) {
			info.initialSelStart = ranges[0];
			info.initialSelEnd = ranges[1];

			if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
				info.setInitialSurroundingText(text);
			}
		}

		connection = new VelixInputConnection(view);
		return connection;
	}

	/** Rust 側の依頼を反映する。 */
	void apply(int flags, int[] output) {
		boolean changed = (flags & Native.INPUT) != 0;

		if (changed) {
			kind = output[Native.OUT_INPUT_KIND];
		}

		if (changed || (flags & Native.RESTART_INPUT) != 0) {
			manager.restartInput(view);
		} else if ((flags & Native.SELECTION) != 0) {
			int i = Native.OUT_SELECTION;

			manager.updateSelection(view, output[i], output[i + 1], output[i + 2], output[i + 3]);
		}

		if (changed && !isEditing()) {
			manager.hideSoftInputFromWindow(view.getWindowToken(), 0);
		} else if (isEditing() && (changed || (flags & Native.SHOW_KEYBOARD) != 0)) {
			manager.showSoftInput(view, 0);
		}
	}

	/** 編集のまとまりの途中かを返す。 */
	boolean isBatching() {
		return connection != null && connection.isBatching();
	}

	/** 欄の種類を Android の inputType に直す。番号は src/output.rs の encode_kind と同じ。 */
	private int inputType() {
		boolean secure = (kind & SECURE) != 0;
		int text = InputType.TYPE_CLASS_TEXT;

		switch (kind & 0xff) {
			case 1:
				int number = InputType.TYPE_CLASS_NUMBER;

				return secure
						? number | InputType.TYPE_NUMBER_VARIATION_PASSWORD
						: number
								| InputType.TYPE_NUMBER_FLAG_DECIMAL
								| InputType.TYPE_NUMBER_FLAG_SIGNED;
			case 4:
				return InputType.TYPE_CLASS_PHONE;
			case 2:
				text |= InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS;
				break;
			case 3:
				text |= InputType.TYPE_TEXT_VARIATION_URI;
				break;
			default:
				break;
		}

		if (secure) {
			return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD;
		}

		return (kind & MULTILINE) != 0 ? text | InputType.TYPE_TEXT_FLAG_MULTI_LINE : text;
	}

	/** 実行キーの表示を選ぶ。 */
	private int imeAction() {
		if ((kind & MULTILINE) != 0) {
			return EditorInfo.IME_ACTION_NONE | EditorInfo.IME_FLAG_NO_ENTER_ACTION;
		}

		return (kind & 0xff) == 5 ? EditorInfo.IME_ACTION_SEARCH : EditorInfo.IME_ACTION_DONE;
	}
}
