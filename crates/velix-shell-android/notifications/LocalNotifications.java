/**
 * Activity の UI スレッドで、明示的に許可されたローカル通知を扱う。
 * 端末の判定を毎回読み、起動時の照会だけではチャンネルも作らない。
 */
package dev.velix.shell;

import android.Manifest;
import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Handler;

/** 一つのビューが所有する。Rust の Host が返答を受け取るまでは次の表示を受け付けない。 */
final class LocalNotifications implements VelixView.Notifications {
	private static final String CHANNEL = "velix.local";
	private static final int REQUEST_CODE = 0x5611;
	private static final int PROMPT = 0;
	private static final int GRANTED = 1;
	private static final int DENIED = 2;
	private static final int POSTED = 3;
	private static final int UNAVAILABLE = 4;
	private static final int FAILED = 6;

	private final VelixView view;
	private final Activity activity;
	private final Handler handler;
	private long pending;
	private long asking;

	/** Activity が終了するとビューと一緒に破棄する。 */
	LocalNotifications(VelixView view, Activity activity, Handler handler) {
		this.view = view;
		this.activity = activity;
		this.handler = handler;
	}

	/** OS がサービスを提供しているかを調べる。 */
	@Override
	public boolean available() {
		return activity.getSystemService(NotificationManager.class) != null;
	}

	/** 起動時は JNI 内でホストを構築中のため、処理は必ず次のイベントに回す。 */
	@Override
	public boolean start(long token, int action, String title, String body) {
		if (pending != 0 || token <= 0) {
			return false;
		}

		if (asking != 0 && action == 1) {
			return false;
		}

		pending = token;

		if (handler.post(() -> run(token, action, title, body))) {
			return true;
		}

		pending = 0;
		return false;
	}

	/** OS に渡した確認画面は閉じず、後から届く決定を別の依頼に転送しない。 */
	@Override
	public void cancel(long token) {
		if (token == pending) {
			pending = 0;
		}
	}

	/** 許可、アプリ全体とチャンネル単位の無効化をすべて反映する。 */
	private int state() {
		NotificationManager manager = activity.getSystemService(NotificationManager.class);

		if (manager == null) {
			return UNAVAILABLE;
		}

		if (Build.VERSION.SDK_INT >= 33
				&& activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)
						!= PackageManager.PERMISSION_GRANTED) {
			boolean decided = activity.getSharedPreferences(CHANNEL, Context.MODE_PRIVATE)
					.getBoolean("decided", false);

			return decided || activity.shouldShowRequestPermissionRationale(
					Manifest.permission.POST_NOTIFICATIONS) ? DENIED : PROMPT;
		}

		if (!manager.areNotificationsEnabled()) {
			return DENIED;
		}

		NotificationChannel channel = manager.getNotificationChannel(CHANNEL);

		if (channel != null && channel.getImportance() == NotificationManager.IMPORTANCE_NONE) {
			return DENIED;
		}

		return GRANTED;
	}

	/** 確認と投稿はフォーカスのある画面からだけ行う。照会はいつでも行える。 */
	private void run(long token, int action, String title, String body) {
		if (pending != token || view.hostId() == 0) {
			return;
		}

		try {
			int result = state();

			if (action != 0 && (!view.isAttachedToWindow() || !view.hasWindowFocus())) {
				result = DENIED;
			} else if (action == 1 && result == PROMPT && Build.VERSION.SDK_INT >= 33) {
				asking = token;
				activity.requestPermissions(
						new String[] { Manifest.permission.POST_NOTIFICATIONS }, REQUEST_CODE);
				return;
			} else if (action == 2) {
				result = result == GRANTED ? post(title, body) : result == PROMPT ? DENIED : result;
			}

			finish(token, result);
		} catch (SecurityException rejected) {
			if (asking == token) {
				asking = 0;
			}

			finish(token, DENIED);
		} catch (RuntimeException error) {
			if (asking == token) {
				asking = 0;
			}

			finish(token, FAILED);
		}
	}

	/** 通知は毎回同じ識別子で置き換え、音、振動、外部リンクを指定しない。 */
	private int post(String title, String body) {
		NotificationManager manager = activity.getSystemService(NotificationManager.class);

		if (manager == null) {
			return UNAVAILABLE;
		}

		NotificationChannel channel = new NotificationChannel(
				CHANNEL, "アプリからのお知らせ", NotificationManager.IMPORTANCE_LOW);

		channel.setSound(null, null);
		channel.enableVibration(false);
		manager.createNotificationChannel(channel);

		if (state() != GRANTED) {
			return DENIED;
		}

		Notification item = new Notification.Builder(activity, CHANNEL)
				.setSmallIcon(android.R.drawable.ic_dialog_info)
				.setContentTitle(title)
				.setContentText(body)
				.setVisibility(Notification.VISIBILITY_PRIVATE)
				.setOnlyAlertOnce(true)
				.build();

		manager.notify(CHANNEL, 1, item);
		return POSTED;
	}

	/** 関係する OS 応答だけを処理し、決定の有無だけをアプリ専用領域に覚える。 */
	@Override
	public boolean receive(int code, String[] permissions, int[] results) {
		if (code != REQUEST_CODE || asking == 0) {
			return false;
		}

		long token = asking;

		asking = 0;

		try {
			if (results.length == 0) {
				finish(token, state());
			} else if (results.length == 1 && permissions.length == 1
					&& Manifest.permission.POST_NOTIFICATIONS.equals(permissions[0])) {
				activity.getSharedPreferences(CHANNEL, Context.MODE_PRIVATE)
						.edit().putBoolean("decided", true).apply();
				finish(token, state());
			} else {
				finish(token, FAILED);
			}
		} catch (RuntimeException error) {
			finish(token, FAILED);
		}

		return true;
	}

	/** 完了から新しい依頼が発生しても古い処理を二度完了させない。 */
	private void finish(long token, int code) {
		if (pending != token || view.hostId() == 0) {
			return;
		}

		pending = 0;
		Native.notificationResult(view.hostId(), token, code);
		view.flush();
	}
}
