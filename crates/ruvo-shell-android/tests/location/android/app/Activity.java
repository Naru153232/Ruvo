/** 位置の検査に使う、許可の状態だけを持つ画面。 */
package android.app;

import android.content.pm.PackageManager;
import android.location.LocationManager;
import java.util.concurrent.Executor;

/** 許可画面は開かず、開いた回数を数える。 */
public final class Activity {
	public final LocationManager manager = new LocationManager();
	public int permission = PackageManager.PERMISSION_DENIED;
	public int prompts;

	/** 許可画面を開く処理の中で OS が行うこと。 */
	public Runnable onPrompt;

	/** 測位サービスを返す。 */
	public <T> T getSystemService(Class<T> type) {
		return type.cast(manager);
	}

	/** 今の許可を返す。 */
	public int checkSelfPermission(String name) {
		return permission;
	}

	/** 説明が必要な状態は使わない。 */
	public boolean shouldShowRequestPermissionRationale(String name) {
		return false;
	}

	/** 開いた回数を数える。 */
	public void requestPermissions(String[] names, int code) {
		prompts++;

		if (onPrompt != null) {
			onPrompt.run();
		}
	}

	/** その場で行う実行先を返す。 */
	public Executor getMainExecutor() {
		return Runnable::run;
	}
}
