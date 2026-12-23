/**
 * アプリの始まりから終わりまでを Android から受け取る。
 *
 * 主な機能
 * - 端まで広げた画面の用意と、説明の表示
 * - 前面、非アクティブ、背面の切り替わりと、戻る操作、メモリ警告の通知
 * - アプリを開いたリンクの受け取り
 */
package dev.velix.shell;

import android.app.Activity;
import android.content.ComponentCallbacks2;
import android.content.Intent;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.drawable.ColorDrawable;
import android.os.Build;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.TextView;
import android.window.OnBackInvokedDispatcher;

/** 画面全体を1つの VelixView で表示する。 */
public final class MainActivity extends Activity implements VelixView.StatusListener {
	private VelixView view;
	private TextView status;

	/** 画面を作る。 */
	@Override
	protected void onCreate(Bundle state) {
		super.onCreate(state);
		view = new VelixView(this, this);
		status = new TextView(this);
		status.setGravity(Gravity.START);
		status.setMaxLines(6);
		status.setTextSize(14);
		int margin = Math.round(getResources().getDisplayMetrics().density * 8);

		status.setPadding(margin, margin, margin, margin);
		status.setOnApplyWindowInsetsListener((label, insets) -> {
			WindowMetrics metrics = new WindowMetrics(label, insets);

			label.setPadding(margin + (int) metrics.values[3], margin + (int) metrics.values[4],
					margin + (int) metrics.values[5], margin);
			return insets;
		});
		status.setVisibility(View.GONE);
		FrameLayout root = new FrameLayout(this);

		root.addView(view);
		root.addView(status, new FrameLayout.LayoutParams(
				FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.TOP));
		setContentView(root);
		drawBehindBars();
		view.requestFocus();

		if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
			getOnBackInvokedDispatcher()
					.registerOnBackInvokedCallback(
							OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::goBack);
		}

		// 作り直された画面では、前に開いたリンクをもう一度開かない。
		if (state == null) {
			openLink(getIntent());
		}
	}

	/** 動いている間にリンクで開かれた。 */
	@Override
	protected void onNewIntent(Intent intent) {
		super.onNewIntent(intent);
		setIntent(intent);
		openLink(intent);
	}

	/** リンクによる起動だけを画面に伝える。履歴からの再開では、済んだリンクを開き直さない。 */
	private void openLink(Intent intent) {
		if (intent == null
				|| !Intent.ACTION_VIEW.equals(intent.getAction())
				|| (intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0) {
			return;
		}

		String link = intent.getDataString();

		if (link != null) {
			view.openLink(link);
		}
	}

	/** システムバーと切り欠きの後ろまで描く。隠れる幅は、アプリがセーフエリアとして扱う。 */
	@SuppressWarnings("deprecation")
	private void drawBehindBars() {
		Window window = getWindow();

		window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
		window.setStatusBarColor(Color.TRANSPARENT);
		window.setNavigationBarColor(Color.TRANSPARENT);

		if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
			WindowManager.LayoutParams attributes = window.getAttributes();

			attributes.layoutInDisplayCutoutMode =
					Build.VERSION.SDK_INT >= Build.VERSION_CODES.R
							? WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
							: WindowManager.LayoutParams
									.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
			window.setAttributes(attributes);
		}

		if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
			window.setDecorFitsSystemWindows(false);
		}

		updateColors();
	}

	/** 配色に合わせて、説明の色を選び、バーの上の文字を、明るい画面では暗く、暗い画面では明るくする。 */
	@SuppressWarnings("deprecation")
	private void updateColors() {
		int background = isDark() ? Color.BLACK : Color.WHITE;

		getWindow().setBackgroundDrawable(new ColorDrawable(background));
		status.setBackgroundColor(background);
		status.setTextColor(isDark() ? Color.WHITE : Color.BLACK);
		View decor = getWindow().getDecorView();

		if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
			int mask =
					WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
							| WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
			WindowInsetsController controller = decor.getWindowInsetsController();

			if (controller != null) {
				controller.setSystemBarsAppearance(isDark() ? 0 : mask, mask);
			}

			return;
		}

		int flags =
				View.SYSTEM_UI_FLAG_LAYOUT_STABLE
						| View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
						| View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN;

		if (!isDark()) {
			flags |=
					View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
							| View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
		}

		decor.setSystemUiVisibility(flags);
	}

	/** 暗い配色かを返す。 */
	private boolean isDark() {
		int night = getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK;

		return night == Configuration.UI_MODE_NIGHT_YES;
	}

	/** 画面の上端に説明を出し、修正前の画面を残す。null なら消す。 */
	@Override
	public void onStatus(String message) {
		status.setText(message);
		status.setVisibility(message == null ? View.GONE : View.VISIBLE);
	}

	/** 見えるようになった。まだ操作はできない。 */
	@Override
	protected void onStart() {
		super.onStart();
		view.setLifecycle(Native.INACTIVE);
	}

	/** このビューの撮影の結果だけを引き取り、他の画面からの結果は親に返す。 */
	@Override
	protected void onActivityResult(int request, int result, Intent data) {
		if (view == null || !view.captureResult(request, result, data)) {
			super.onActivityResult(request, result, data);
		}
	}

	/** 通知や位置の許可結果を依頼したビューへ返し、無関係な結果は親に任せる。 */
	@Override
	public void onRequestPermissionsResult(int code, String[] permissions, int[] results) {
		if (view == null || !view.permissionResult(code, permissions, results)) {
			super.onRequestPermissionsResult(code, permissions, results);
		}
	}

	/** 操作できるようになった。設定画面で変わった値も読み直す。 */
	@Override
	protected void onResume() {
		super.onResume();
		view.setLifecycle(Native.ACTIVE);
		view.updateMetrics();
	}

	/** 操作できなくなる。画面分割などでは見えたままなので、描画は続ける。 */
	@Override
	protected void onPause() {
		view.setLifecycle(Native.INACTIVE);
		super.onPause();
	}

	/** 見えなくなった。 */
	@Override
	protected void onStop() {
		view.setLifecycle(Native.BACKGROUND);
		super.onStop();
	}

	/** 画面が捨てられる。通信と Engine も終わらせる。 */
	@Override
	protected void onDestroy() {
		view.shutDown();
		super.onDestroy();
	}

	/** 回転や配色の変更。Activity は作り直されない。 */
	@Override
	public void onConfigurationChanged(Configuration configuration) {
		super.onConfigurationChanged(configuration);
		updateColors();
		view.updateMetrics();
	}

	/** メモリの使用を減らすよう求められた。 */
	@Override
	public void onTrimMemory(int level) {
		super.onTrimMemory(level);
		view.trimMemory(level);
	}

	/** メモリが尽きかけている。 */
	@Override
	@SuppressWarnings("deprecation")
	public void onLowMemory() {
		super.onLowMemory();
		view.trimMemory(ComponentCallbacks2.TRIM_MEMORY_COMPLETE);
	}

	/** 戻る操作。Android 12 以前で呼ばれる。 */
	@Override
	@SuppressWarnings("deprecation")
	public void onBackPressed() {
		goBack();
	}

	/** アプリが使わなければ背面へ回す。終わらせないので、開き直しても状態が残る。 */
	private void goBack() {
		if (!view.goBack()) {
			moveTaskToBack(true);
		}
	}
}
