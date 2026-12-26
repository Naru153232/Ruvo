/**
 * アプリから届いた表示データを保存し、置かれているウィジェットを描き直す。
 * 保存先はこのアプリだけが読める設定ファイルで、データは Engine が計算と検査を終えている。
 */
package dev.ruvo.shell;

import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProviderInfo;
import android.content.ComponentName;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.util.Log;
import android.widget.RemoteViews;

/** アプリの画面が開いている間、UI スレッドで使う。 */
final class WidgetUpdater implements RuvoView.Widgets {
	/** 端末の言語に合わせる。日本語以外では英語にする。 */
	private static String text(String japanese, String english) {
		return java.util.Locale.getDefault().getLanguage().equals("ja") ? japanese : english;
	}

	private static final String STORE = "ruvo.widgets";
	private static final int UPDATED = 0;
	private static final int UNKNOWN = 1;
	private static final int FAILED = 2;

	private final Context context;

	/** 画面より長く残る、アプリ全体の Context だけを持つ。 */
	WidgetUpdater(Context context) {
		this.context = context.getApplicationContext();
	}

	/** 保存した表示データを返す。まだなければ null。 */
	static String read(Context context, String name) {
		return store(context).getString(name, null);
	}

	/** ウィジェットだけに使う保存先を返す。 */
	private static SharedPreferences store(Context context) {
		return context.getSharedPreferences(STORE, Context.MODE_PRIVATE);
	}

	/** ホーム画面がウィジェットに対応する端末かを返す。 */
	@Override
	public boolean available() {
		return context.getPackageManager().hasSystemFeature(PackageManager.FEATURE_APP_WIDGETS)
				&& AppWidgetManager.getInstance(context) != null;
	}

	/** 表示を組み立てられることを確かめてから保存する。まだ置かれていなくても保存は行う。 */
	@Override
	public int update(String name, String content) {
		try {
			AppWidgetManager manager = AppWidgetManager.getInstance(context);
			ComponentName component = manager == null ? null : find(manager, name);

			if (component == null) {
				return UNKNOWN;
			}

			RemoteViews views = WidgetViews.create(context, content);

			if (!store(context).edit().putString(name, content).commit()) {
				return FAILED;
			}

			manager.updateAppWidget(component, views);
			return UPDATED;
		} catch (RuntimeException error) {
			Log.e("Ruvo", text("ウィジェットを更新できません", "Cannot update the widget"), error);
			return FAILED;
		}
	}

	/** 名前に対応する受け口を、このアプリの登録から探す。 */
	private ComponentName find(AppWidgetManager manager, String name) {
		for (AppWidgetProviderInfo info
				: manager.getInstalledProvidersForPackage(context.getPackageName(), null)) {
			if (name.equals(WidgetProvider.nameOf(context, info.provider))) {
				return info.provider;
			}
		}

		return null;
	}
}
