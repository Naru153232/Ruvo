/**
 * ウィジェットを置いた、端末を再起動した、などの連絡を OS から受け取る。
 * アプリの画面がなくても呼ばれるので、JS は動かさず、保存済みの表示データだけを使う。
 */
package dev.velix.shell;

import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.ComponentName;
import android.content.Context;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;

/** ウィジェット1種類ごとの受け口。マニフェストの番号と名前の対応を読む。 */
public class WidgetProvider extends AppWidgetProvider {
	private static final String NAME_KEY = "dev.velix.widget";
	private static final String NAME_PREFIX = "velix:";

	/** 置かれているものに、最後に保存した中身を表示する。 */
	@Override
	public void onUpdate(Context context, AppWidgetManager manager, int[] ids) {
		String name = nameOf(context, new ComponentName(context, getClass()));

		if (name == null) {
			return;
		}

		manager.updateAppWidget(ids, WidgetViews.create(context, WidgetUpdater.read(context, name)));
	}

	/** 受け口に対応する、アプリのコードで使う名前を返す。Velix のものでなければ null。 */
	static String nameOf(Context context, ComponentName component) {
		try {
			ActivityInfo info = context.getPackageManager()
					.getReceiverInfo(component, PackageManager.GET_META_DATA);
			String value = info.metaData == null ? null : info.metaData.getString(NAME_KEY);

			if (value == null || !value.startsWith(NAME_PREFIX)) {
				return null;
			}

			return value.substring(NAME_PREFIX.length());
		} catch (PackageManager.NameNotFoundException missing) {
			return null;
		}
	}

	// OS は種類をクラスで見分ける。設定の順に、マニフェストから使う分だけを登録する。

	/** 1 番目の種類。 */
	public static final class Slot1 extends WidgetProvider {}

	/** 2 番目の種類。 */
	public static final class Slot2 extends WidgetProvider {}

	/** 3 番目の種類。 */
	public static final class Slot3 extends WidgetProvider {}

	/** 4 番目の種類。 */
	public static final class Slot4 extends WidgetProvider {}

	/** 5 番目の種類。 */
	public static final class Slot5 extends WidgetProvider {}

	/** 6 番目の種類。 */
	public static final class Slot6 extends WidgetProvider {}

	/** 7 番目の種類。 */
	public static final class Slot7 extends WidgetProvider {}

	/** 8 番目の種類。 */
	public static final class Slot8 extends WidgetProvider {}
}
