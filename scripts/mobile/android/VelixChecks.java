/** 検査用同梱版の画面に複数指、IME、通知、撮影と位置の操作を送り、結果を確かめる。 */
package dev.velix.checks;

import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.Activity;
import android.app.Notification;
import android.app.NotificationManager;
import android.os.Build;
import android.service.notification.StatusBarNotification;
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
			check(target.matches("dev\\.velix\\.verify\\.v[0-9]+\\.(touch|input|notifications|denied|camera|location)"), "対象の識別子");
			window = getUiAutomation(UiAutomation.FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES);
			activity = startActivitySync(new Intent()
					.setClassName(target, "dev.velix.shell.MainActivity")
					.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));

			if (target.endsWith(".touch")) {
				touches();
			} else if (target.endsWith(".input")) {
				composition();
			} else if (target.endsWith(".location")) {
				locationDenied();
			} else if (target.endsWith(".camera")) {
				new CameraChecks(this).exercise();
			} else {
				notifications(target.endsWith(".notifications"));
			}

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
		if (!valid) {
			throw new AssertionError(detail);
		}
	}

	/** 検査対象が公開する文字または入力欄を検索する。ほかのアプリの内容は取得しない。 */
	private AccessibilityNodeInfo find(AccessibilityNodeInfo node, String label) {
		if (node == null || node.getPackageName() == null
				|| !target.contentEquals(node.getPackageName())) {
			return null;
		}

		if (node.isVisibleToUser() && (label == null ? node.isEditable() : label.equals(node.getText()))) {
			return node;
		}

		for (int i = 0; i < node.getChildCount(); i++) {
			AccessibilityNodeInfo child = find(node.getChild(i), label);

			if (child != null) {
				return child;
			}
		}

		return null;
	}

	/** 描画と読み上げ用の要素の更新を待つ。 */
	AccessibilityNodeInfo visible(String label) {
		long limit = SystemClock.uptimeMillis() + 5000;

		do {
			AccessibilityNodeInfo match = find(window.getRootInActiveWindow(), label);

			if (match != null) {
				return match;
			}

			SystemClock.sleep(75);
		} while (SystemClock.uptimeMillis() < limit);

		throw new AssertionError("表示を確認できません " + (label == null ? "入力欄" : label));
	}

	/** 位置の許可は拒否だけを選び、実際の測位は開始させない。 */
	private void locationDenied() {
		visible("いまの座標");

		if (Build.VERSION.SDK_INT < 30) {
			visible("この環境では利用できません");
			return;
		}

		check(activity.checkSelfPermission(android.Manifest.permission.ACCESS_COARSE_LOCATION)
				!= android.content.pm.PackageManager.PERMISSION_GRANTED, "初回利用の検査対象");
		decide(false, true);
		visible("位置情報の利用が許可されていません");
		visible("現在地を確認");
		check(activity.checkSelfPermission(android.Manifest.permission.ACCESS_COARSE_LOCATION)
				!= android.content.pm.PackageManager.PERMISSION_GRANTED, "測位の許可なし");
	}

	/** 検査アプリの名前と権限の種類が一致する標準ダイアログだけを操作する。 */
	private void decide(boolean allow, boolean location) {
		check(!location || !allow, "位置を許可する試験は行わない");
		AccessibilityServiceInfo service = window.getServiceInfo();

		service.flags |= AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS;
		window.setServiceInfo(service);
		String name = activity.getApplicationInfo().loadLabel(activity.getPackageManager()).toString();
		String prefix = location ? "VelixPosition" : "VelixTeaTest";

		check(name.matches(prefix + "[0-9]{6}"), "検査用アプリ名");
		String label = location ? "現在地を確認" : "通知の許可を求める";

		check(visible(label).performAction(AccessibilityNodeInfo.ACTION_CLICK), "許可の照会");
		String stage = "アプリの応答待ち";
		long limit = SystemClock.uptimeMillis() + 6000;

		do {
			SystemClock.sleep(120);
			AccessibilityNodeInfo root = window.getRootInActiveWindow();

			if (root == null || root.getPackageName() == null) {
				continue;
			}

			String owner = root.getPackageName().toString();

			if (target.equals(owner)) {
				if (find(root, location ? "位置情報の利用が許可されていません" : "オフ") != null) {
					stage = "アプリで拒否";
				} else if (find(root, label) != null) {
					stage = "アプリの許可ボタン";
				}

				continue;
			}

			check(owner.matches("com[.](google[.])?android[.]permissioncontroller"), "OS の許可画面");
			stage = "検査対象の名前を照合中";

			if (root.findAccessibilityNodeInfosByText(name).isEmpty()) {
				continue;
			}

			String english = location ? "location" : "notification";
			String japanese = location ? "位置情報" : "通知";

			check(!root.findAccessibilityNodeInfosByText(english).isEmpty()
					|| !root.findAccessibilityNodeInfosByText(japanese).isEmpty(), "許可の種類");
			String button = allow ? "permission_allow_button" : "permission_deny_button";
			var choices = root.findAccessibilityNodeInfosByViewId(owner + ":id/" + button);

			if (choices.isEmpty() && !owner.equals("com.android.permissioncontroller")) {
				choices = root.findAccessibilityNodeInfosByViewId("com.android.permissioncontroller:id/" + button);
			}

			stage = "対象ボタンの数 " + choices.size();

			if (choices.size() == 1 && choices.get(0).isVisibleToUser() && choices.get(0).isEnabled()) {
				check(choices.get(0).performAction(AccessibilityNodeInfo.ACTION_CLICK), "回答の選択");
				return;
			}
		} while (SystemClock.uptimeMillis() < limit);

		throw new AssertionError("検査アプリ用の許可画面を確認できません " + stage);
	}

	/** 他アプリの通知を読まず、検査用アプリが出した一件の識別子、本文、置換を調べる。 */
	private void notifications(boolean allow) {
		NotificationManager center = activity.getSystemService(NotificationManager.class);

		visible("お茶の時間");
		check(center.getActiveNotifications().length == 0, "起動時は投稿しない");

		if (Build.VERSION.SDK_INT >= 33) {
			visible("未設定");
			decide(allow, false);
			visible(allow ? "オン" : "オフ");
			check(center.getActiveNotifications().length == 0, "許可だけでは投稿しない");

			if (!allow) {
				check(visible("設定を再確認").performAction(AccessibilityNodeInfo.ACTION_CLICK), "再確認");
				visible("オフ");
				check(find(window.getRootInActiveWindow(), "通知を送る") == null, "拒否時の投稿禁止");
				check(find(window.getRootInActiveWindow(), "通知の許可を求める") == null, "再申請なし");
				return;
			}
		}

		for (int i = 0; i < 2; i++) {
			check(visible("通知を送る").performAction(AccessibilityNodeInfo.ACTION_CLICK), "投稿の押下");
			visible("通知を送信しました");
			SystemClock.sleep(500);
			StatusBarNotification[] entries = center.getActiveNotifications();

			check(entries.length == 1, "一件だけ投稿");
			check(target.equals(entries[0].getPackageName()), "自分の通知");
			check("velix.local".equals(entries[0].getTag()), "同じ識別子");
			Notification item = entries[0].getNotification();

			check("お茶の時間".contentEquals(item.extras.getCharSequence(Notification.EXTRA_TITLE)), "題名");
			check("温かい一杯で、ひと息つきませんか。".contentEquals(
					item.extras.getCharSequence(Notification.EXTRA_TEXT)), "本文");
		}

		center.cancel("velix.local", 1);
	}

	/** メインスレッドで前面の画面を照合する。検査用ビューの外に入力を送らない。 */
	View focused() {
		check(activity.hasWindowFocus(), "ウィンドウのフォーカス");
		View view = activity.getCurrentFocus();

		check(view != null && view.isShown() && view.getWidth() > 0, "描画面のフォーカス");
		return view;
	}

	/** メインスレッドでの失敗も検査の呼び出し元へ伝える。 */
	void main(Runnable run) throws Exception {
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

			if (ready.get(2, TimeUnit.SECONDS)) {
				return;
			}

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
