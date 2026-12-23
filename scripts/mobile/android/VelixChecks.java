/** 検査用同梱版の画面に複数指と IME の操作を送り、入力後の表示を確かめる。 */
package dev.velix.checks;

import android.app.Activity;
import android.app.Instrumentation;
import android.app.UiAutomation;
import android.content.Intent;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.MotionEvent;
import android.view.View;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;

/** Android の公開 API だけを使う。アプリのソースや追加の権限には依存しない。 */
public final class VelixChecks extends Instrumentation {
	private String target;
	private Activity activity;
	private UiAutomation window;

	/** アプリのメインスレッドを占有しないよう検査専用のスレッドを開始する。 */
	@Override
	public void onCreate(Bundle args) {
		super.onCreate(args);
		start();
	}

	/** 専用 ID と起動する画面を限定し、例外や確認できなかった条件を実行元へ返す。 */
	@Override
	public void onStart() {
		Bundle result = new Bundle();
		int code = Activity.RESULT_CANCELED;
		try {
			target = getTargetContext().getPackageName();
			check(target.matches("dev\\.velix\\.verify\\.v[0-9]+\\.(touch|input)"), "対象の識別子");
			window = getUiAutomation(UiAutomation.FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES);
			activity = startActivitySync(new Intent()
					.setClassName(target, "dev.velix.shell.MainActivity")
					.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
			if (target.endsWith(".touch")) touches();
			else composition();
			result.putString("stream", "OK " + target + "\n");
			code = Activity.RESULT_OK;
		} catch (Throwable error) {
			result.putString("stream", "検査失敗 " + error + "\n");
		} finally {
			finish(code, result);
		}
	}

	/** チェックに失敗した時点で次の入力を取りやめる。 */
	private static void check(boolean valid, String detail) {
		if (!valid) throw new AssertionError(detail);
	}

	/** 検査対象が公開する文字または入力欄を検索する。ほかのアプリの内容は取得しない。 */
	private AccessibilityNodeInfo find(AccessibilityNodeInfo node, String label) {
		if (node == null || node.getPackageName() == null
				|| !target.contentEquals(node.getPackageName())) return null;
		if (node.isVisibleToUser() && (label == null ? node.isEditable() : label.equals(node.getText()))) {
			return node;
		}
		for (int i = 0; i < node.getChildCount(); i++) {
			AccessibilityNodeInfo child = find(node.getChild(i), label);
			if (child != null) return child;
		}
		return null;
	}

	/** 描画と読み上げ用の要素の更新を待つ。 */
	private AccessibilityNodeInfo visible(String label) {
		long limit = SystemClock.uptimeMillis() + 5000;
		do {
			AccessibilityNodeInfo match = find(window.getRootInActiveWindow(), label);
			if (match != null) return match;
			SystemClock.sleep(75);
		} while (SystemClock.uptimeMillis() < limit);
		throw new AssertionError("表示を確認できません " + (label == null ? "入力欄" : label));
	}

	/** メインスレッドで前面の画面を照合する。検査用ビューの外に入力を送らない。 */
	private View focused() {
		check(activity.hasWindowFocus(), "ウィンドウのフォーカス");
		View view = activity.getCurrentFocus();
		check(view != null && view.isShown() && view.getWidth() > 0, "描画面のフォーカス");
		return view;
	}

	/** メインスレッドでの失敗も検査の呼び出し元へ伝える。 */
	private void main(Runnable run) throws Exception {
		FutureTask<Void> job = new FutureTask<>(run, null);
		runOnMainSync(job);
		job.get(5, TimeUnit.SECONDS);
	}

	/** 二本目を追加してから、先に一本目を離し、残った指だけを取り消す。 */
	private void touches() throws Exception {
		visible("最大 0 点");
		long start = SystemClock.uptimeMillis();
		send(start, MotionEvent.ACTION_DOWN, 3);
		visible("接触中 1 点");
		send(start, MotionEvent.ACTION_POINTER_DOWN | (1 << MotionEvent.ACTION_POINTER_INDEX_SHIFT), 3, 7);
		visible("接触中 2 点");
		visible("最大 2 点");
		send(start, MotionEvent.ACTION_MOVE, 7, 3);
		send(start, MotionEvent.ACTION_POINTER_UP, 3, 7);
		visible("接触中 1 点");
		send(start, MotionEvent.ACTION_CANCEL, 7);
		visible("接触中 0 点");
		visible("最大 2 点");
		check(visible("リセット").performAction(AccessibilityNodeInfo.ACTION_CLICK), "記録を消す");
		visible("最大 0 点");
	}

	/** 配列の位置と指の番号を別にし、移動で配列の順序が入れ替わる状況を試す。 */
	private void send(long start, int action, int... ids) throws Exception {
		main(() -> {
			View view = focused();
			MotionEvent.PointerProperties[] props = new MotionEvent.PointerProperties[ids.length];
			MotionEvent.PointerCoords[] coords = new MotionEvent.PointerCoords[ids.length];
			for (int i = 0; i < ids.length; i++) {
				props[i] = new MotionEvent.PointerProperties();
				props[i].id = ids[i];
				props[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
				coords[i] = new MotionEvent.PointerCoords();
				coords[i].x = view.getWidth() * (ids[i] == 3 ? 0.3f : 0.7f);
				coords[i].y = view.getHeight() * (action == MotionEvent.ACTION_MOVE ? 0.45f : 0.4f);
				coords[i].pressure = 1;
				coords[i].size = 1;
			}
			MotionEvent event = MotionEvent.obtain(start, SystemClock.uptimeMillis(), action,
					ids.length, props, coords, 0, 0, 1, 1, 0, 0, InputDevice.SOURCE_TOUCHSCREEN, 0);
			try {
				check(view.dispatchTouchEvent(event), "指の操作 " + action);
			} finally {
				event.recycle();
			}
		});
	}

	/** クリック通知と描画の後で入力接続を作れる状態になったことを確認する。 */
	private void waitForEditor() throws Exception {
		long end = SystemClock.uptimeMillis() + 5000;
		while (SystemClock.uptimeMillis() < end) {
			FutureTask<Boolean> ready = new FutureTask<>(() -> focused().onCheckIsTextEditor());
			runOnMainSync(ready);
			if (ready.get(2, TimeUnit.SECONDS)) return;
			SystemClock.sleep(60);
		}
		throw new AssertionError("入力欄にフォーカスがありません");
	}

	/** 仮名の更新、漢字への確定、再変換、絵文字削除と接続の失効を同じ入力欄で確認する。 */
	private void composition() throws Exception {
		visible("こんにちは");
		check(visible(null).performAction(AccessibilityNodeInfo.ACTION_CLICK), "入力開始");
		waitForEditor();
		main(() -> {
			View view = focused();
			InputConnection ime = view.onCreateInputConnection(new EditorInfo());
			check(ime != null, "入力接続");
			check(ime.setComposingText("さ", 1), "一文字目");
			check(ime.setComposingText("さくら", 1), "変換中の文字");
			check("さくら".equals(ime.getTextBeforeCursor(12, 0)), "候補の更新");
			check(ime.commitText("桜", 1), "確定");
			check(ime.commitText("🌸", 1), "絵文字");
			check(ime.setComposingRegion(0, 1), "再変換");
			check(ime.setComposingText("さくら", 1), "仮名に戻す");
			check("🌸".equals(ime.getTextAfterCursor(4, 0)), "変換範囲の外");
			check(ime.finishComposingText(), "変換の終了");
			check(ime.setSelection(3, 5), "絵文字を選択");
			check("🌸".equals(ime.getSelectedText(0)), "選択した文字");
			check(ime.setSelection(5, 5) && ime.deleteSurroundingTextInCodePoints(1, 0), "絵文字の削除");
			check(ime.setSelection(0, 3) && ime.commitText("桜の丘", 1), "選択範囲を置換");
			InputConnection fresh = view.onCreateInputConnection(new EditorInfo());
			check(fresh != null && !ime.commitText("古い接続", 1), "前の接続を無効化");
			check("桜の丘".equals(fresh.getTextBeforeCursor(12, 0)), "再接続後の値");
		});
		visible("こんにちは、桜の丘");
		visible("桜の丘");
	}
}
