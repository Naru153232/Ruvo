/**
 * Android の代役の上で ApproximateLocation を動かし、測位の順序と後始末を確かめる。
 *
 * 主な機能
 * - 許可、中止、時間切れ、フォーカスの喪失が重なったときの確認
 * - 使わない座標を読まないことの確認
 *
 * tests/location.rs が起動する。座標はすべて架空の値。失敗すると例外で終わる。
 */
package dev.velix.shell;

import android.app.Activity;
import android.content.pm.PackageManager;
import android.location.Location;
import android.location.LocationManager;
import android.os.Build;
import android.os.Handler;

/** 1つの検査に1つ作る。 */
final class LocationTest {
	private static final int REQUEST = 0x5613;
	private static final int TIMEOUT = 15000;
	private static final int GRANTED = PackageManager.PERMISSION_GRANTED;
	private static final int DENIED = PackageManager.PERMISSION_DENIED;

	private final Activity activity = new Activity();
	private final VelixView view = new VelixView();
	private final Handler handler = new Handler();
	private final ApproximateLocation location =
			new ApproximateLocation(view, activity, handler);

	/** 許可の状態を決め、前の検査の記録を消す。 */
	private LocationTest(int permission) {
		activity.permission = permission;
		Native.results.clear();
		Build.VERSION.SDK_INT = 36;
	}

	/** すべての確認を行う。 */
	public static void main(String[] arguments) {
		new LocationTest(GRANTED).locatesOnce();
		new LocationTest(GRANTED).cancelsBeforeStarting();
		new LocationTest(GRANTED).ignoresCancelledReplies();
		new LocationTest(GRANTED).timesOut();
		new LocationTest(GRANTED).survivesReentrantCancel();
		new LocationTest(DENIED).ignoresGrantAfterCancel();
		new LocationTest(DENIED).waitsForFocusAfterGrant();
		new LocationTest(DENIED).doesNotReuseGrant();
		new LocationTest(DENIED).reportsDenial();
		new LocationTest(DENIED).acceptsImmediateEmptyResult();
		new LocationTest(DENIED).staysSilentAfterClose();
		new LocationTest(GRANTED).checksPermissionAgain();
		new LocationTest(GRANTED).cancelsWithoutFocus();
		new LocationTest(GRANTED).reportsFailures();
		new LocationTest(GRANTED).choosesProvider();
	}

	/** 値が同じかを確かめる。 */
	private static void check(String name, Object expected, Object actual) {
		if (!String.valueOf(expected).equals(String.valueOf(actual))) {
			throw new AssertionError(name + ": " + expected + " ではなく " + actual);
		}
	}

	/** 受けた依頼の数を返す。 */
	private int requests() {
		return activity.manager.requests.size();
	}

	/** 最後の依頼を返す。 */
	private LocationManager.Request last() {
		return activity.manager.requests.get(requests() - 1);
	}

	/** 測位を頼み、次の UI 処理まで進める。 */
	private void start(long token) {
		check("受け付ける", true, location.start(token));
		handler.advance(0);
	}

	/** 許可画面の結果を返す。 */
	private boolean answer(int result) {
		String[] names = {"android.permission.ACCESS_COARSE_LOCATION"};

		activity.permission = result;

		return location.receive(REQUEST, names, new int[] {result});
	}

	/** 呼び出しの中では始めず、応答は一件だけ渡す。 */
	private void locatesOnce() {
		check("受け付ける", true, location.start(1));
		check("すぐには始めない", 0, requests());

		handler.advance(0);
		last().reply.accept(new Location());
		check("成功", "[1:0:12.346/-45.676]", Native.results);

		handler.advance(TIMEOUT * 2);
		last().reply.accept(new Location());
		check("一件だけ", 1, Native.results.size());
	}

	/** 始める前の中止では、測位も返答もしない。 */
	private void cancelsBeforeStarting() {
		location.start(1);
		location.cancel(1);
		handler.advance(0);

		check("測位しない", 0, requests());
		check("返答しない", "[]", Native.results);
	}

	/** 中止した依頼の応答は、座標を読まずに捨てる。期限も次の依頼に残さない。 */
	private void ignoresCancelledReplies() {
		Location stale = new Location();

		start(1);
		LocationManager.Request old = last();

		handler.advance(TIMEOUT / 2);
		location.cancel(1);
		check("OS に中止を伝える", 1, old.signal.count);
		check("期限の予約を残さない", 0, handler.size());

		start(2);
		old.reply.accept(stale);
		check("古い座標を読まない", 0, stale.reads);

		handler.advance(TIMEOUT - 1);
		check("古い期限で終わらない", "[]", Native.results);

		handler.advance(1);
		check("自分の期限で終わる", "[2:4]", Native.results);
	}

	/** 時間切れでは OS の測位も止め、遅い応答を読まない。 */
	private void timesOut() {
		Location late = new Location();

		start(1);
		handler.advance(TIMEOUT);
		last().reply.accept(late);

		check("時間切れ", "[1:4]", Native.results);
		check("測位を止める", 1, last().signal.count);
		check("遅い座標を読まない", 0, late.reads);
	}

	/** 中止の処理の中で OS が応答しても、二重に返さない。 */
	private void survivesReentrantCancel() {
		Location late = new Location();

		start(1);
		LocationManager.Request request = last();

		request.signal.onCancel = () -> request.reply.accept(late);
		handler.advance(TIMEOUT);

		check("時間切れだけ", "[1:4]", Native.results);
		check("座標を読まない", 0, late.reads);
	}

	/** 許可画面の間に中止したら、許可されても測位しない。画面が閉じれば次を頼める。 */
	private void ignoresGrantAfterCancel() {
		start(1);
		check("許可画面を開く", 1, activity.prompts);

		location.cancel(1);
		check("許可画面を重ねない", false, location.start(2));
		view.active = false;
		check("結果を引き取る", true, answer(GRANTED));

		view.active = true;
		location.start(3);
		location.resume();
		check("前の許可で測位しない", 0, requests());

		handler.advance(0);
		check("次は測位する", 1, requests());
	}

	/** 許可の後は、フォーカスが戻ってから一回だけ測位する。 */
	private void waitsForFocusAfterGrant() {
		start(1);
		view.active = false;
		answer(GRANTED);
		check("戻るまで待つ", 0, requests());

		view.active = true;
		location.resume();
		location.resume();
		check("一回だけ", 1, requests());
	}

	/** 中止した依頼の許可待ちを、次の依頼に引き継がない。 */
	private void doesNotReuseGrant() {
		start(1);
		view.active = false;
		answer(GRANTED);
		location.cancel(1);

		location.start(2);
		view.active = true;
		location.resume();
		check("引き継がない", 0, requests());

		handler.advance(0);
		check("自分の順番で測位する", 1, requests());
	}

	/** 拒否を伝え、設定での変更を読み直す。 */
	private void reportsDenial() {
		start(1);
		answer(DENIED);
		check("拒否", "[1:2]", Native.results);
		check("拒否の状態", 2, location.permission());

		activity.permission = GRANTED;
		check("設定で許可", 1, location.permission());
	}

	/** 許可画面を開けずにその場で空の結果が届いても、次を頼める。 */
	private void acceptsImmediateEmptyResult() {
		activity.onPrompt = () -> location.receive(REQUEST, new String[0], new int[0]);
		start(1);

		check("中止", "[1:1]", Native.results);
		check("次を頼める", true, location.start(2));
	}

	/** 画面が終わった後の結果は扱わない。 */
	private void staysSilentAfterClose() {
		start(1);
		location.close();

		check("引き取らない", false, answer(GRANTED));
		check("返答しない", "[]", Native.results);
	}

	/** 測位中に許可が取り消されたら、座標を読まない。 */
	private void checksPermissionAgain() {
		Location fix = new Location();

		start(1);
		activity.permission = DENIED;
		last().reply.accept(fix);

		check("拒否", "[1:2]", Native.results);
		check("座標を読まない", 0, fix.reads);
	}

	/** 応答のときに前面で操作できなければ、座標を読まない。 */
	private void cancelsWithoutFocus() {
		Location fix = new Location();

		start(1);
		view.active = false;
		last().reply.accept(fix);

		check("中止", "[1:1]", Native.results);
		check("座標を読まない", 0, fix.reads);
	}

	/** OS の失敗を種類に分け、期限の予約を残さない。 */
	private void reportsFailures() {
		Location rough = new Location();

		activity.manager.failure = new SecurityException();
		start(1);
		handler.advance(TIMEOUT * 2);
		check("OS の拒否", "[1:2]", Native.results);

		activity.manager.failure = null;
		activity.manager.enabled = false;
		start(2);
		check("位置がオフ", "[1:2, 2:3]", Native.results);

		activity.manager.enabled = true;
		start(3);
		last().reply.accept(null);
		check("位置なし", "[1:2, 2:3, 3:3]", Native.results);

		rough.accurate = false;
		start(4);
		last().reply.accept(rough);
		check("精度なし", "[1:2, 2:3, 3:3, 4:3]", Native.results);
		check("精度がなければ読まない", 0, rough.reads);
	}

	/** OS の版と設定に合う測位元を選ぶ。 */
	private void choosesProvider() {
		start(1);
		check("統合した測位元", "fused", last().provider);
		location.cancel(1);

		Build.VERSION.SDK_INT = 30;
		start(2);
		check("API 30", "network", last().provider);
		location.cancel(2);

		activity.manager.providers.clear();
		start(3);
		check("測位元なし", "[3:3]", Native.results);

		Build.VERSION.SDK_INT = 29;
		check("API 29 は非対応", false, location.available());
	}
}
