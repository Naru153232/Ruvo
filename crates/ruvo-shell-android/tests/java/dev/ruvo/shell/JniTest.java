/**
 * デスクトップの JVM で Native を動かし、JNI の境界を確かめる。
 *
 * 主な機能
 * - 開発サーバーとの接続から、文字の入力までの通しの確認
 * - 引数の誤りと、終了した後の呼び出しの確認
 *
 * tests/jni.rs が起動する。引数は接続設定のファイルの中身。失敗すると例外で終わる。
 */
package dev.ruvo.shell;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.concurrent.Semaphore;
import java.util.concurrent.TimeUnit;

/** Android の代わりに Native を呼ぶ。 */
final class JniTest implements HostCallbacks {
	private static final float[] METRICS = {400, 800, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0};

	private final Semaphore events = new Semaphore(0);
	private String clipboard;
	private int lastImpact = -1;
	private long notification;
	private long cancelled;
	private long location;
	private long cancelledLocation;
	private long capture;
	private long stopped;
	private String notice;
	private String decoded;

	/** 通信用のスレッドからの知らせを数える。 */
	@Override
	public void onServerEvent() {
		events.release();
	}

	/** ホストのテストからは端末のファイルに触れない。 */
	@Override
	public String storageDirectory() {
		return null;
	}

	/** 覚えた文字を返す。 */
	@Override
	public String readClipboard() {
		return clipboard;
	}

	/** テスト用の両機能を有効にする。 */
	@Override
	public int deviceSupport() {
		return 3;
	}

	/** 端末のアプリは起動しない。 */
	@Override
	public boolean openUrl(String url) {
		return true;
	}

	/** 文字を覚える。端末のデータには触れない。 */
	@Override
	public boolean writeClipboard(String text) {
		clipboard = text;
		return true;
	}

	/** テスト用の通知窓口を有効にする。 */
	@Override
	public boolean supportsNotifications() {
		return true;
	}

	/** OS に依頼せず引数を記録する。 */
	@Override
	public boolean startNotification(long token, int action, String title, String body, String id,
			String link, int badge, long at) {
		notification = token;
		notice = action + title + body;
		return true;
	}

	/** 取り消した照会の番号を記録する。 */
	@Override
	public void cancelNotification(long token) {
		cancelled = token;
	}

	/** この JVM にはウィジェットを置けない。 */
	@Override
	public boolean supportsWidgets() {
		return false;
	}

	/** 呼ばれない依頼を失敗として返す。 */
	@Override
	public int updateWidget(String name, String content) {
		return 2;
	}

	/** 再生は含めない。 */
	@Override
	public boolean supportsMedia() {
		return false;
	}

	/** 再生は受け付けない。 */
	@Override
	public boolean openMedia(long id, String url, byte[] data) {
		return false;
	}

	/** 開いた再生はない。 */
	@Override
	public void controlMedia(long id, int command, double value) {}

	/** 重ねる表示はない。 */
	@Override
	public void setOverlays(double[] values) {}

	@Override
	public void setNativeViews(String json) {}

	/** OS の部品はない。 */
	@Override
	public String controlSizes() {
		return "[]";
	}

	@Override
	public void setControls(String json) {}

	/** OS の警告は出さない。 */
	@Override
	public void openDialog(String json) {}

	@Override
	public void closeDialog(long id) {}

	/** この JVM では端末を使わずテスト専用の応答を返せる。 */
	@Override
	public boolean supportsLocation() {
		return true;
	}

	/** 許可を求める前の状態を返す。 */
	@Override
	public int locationPermission() {
		return 0;
	}

	/** 番号だけを保持し、端末の位置を取得しない。 */
	@Override
	public boolean startLocation(long token) {
		location = token;
		return true;
	}

	/** キャンセルされた番号を記録する。 */
	@Override
	public void cancelLocation(long token) {
		cancelledLocation = token;
	}

	/** 合成画像を返せることを知らせる。 */
	@Override
	public boolean supportsCamera() {
		return true;
	}

	/** 依頼の番号だけを保存し、システムのカメラは開かない。 */
	@Override
	public boolean startCapture(long token) {
		capture = token;
		return true;
	}

	/** 中止した撮影の番号を覚える。 */
	@Override
	public void cancelCapture(long token) {
		stopped = token;
	}

	/** OS の機能は使わない。 */
	@Override
	public int serviceSupport() {
		return 0;
	}

	@Override
	public boolean startService(int kind, long token, String request) {
		return false;
	}

	@Override
	public void cancelService(long token) {
	}

	/** 接続の結果は、この試験では使わない。 */
	@Override
	public void socketResult(long token, int code, boolean json, byte[] body) {
	}

	/** 画面の設定は使わない。 */
	@Override
	public void setScreen(boolean statusBarHidden, int statusBarContent, int orientation,
			boolean keepAwake) {
	}

	/** 振動を出さず、種別を記録する。 */
	@Override
	public boolean impact(int style) {
		lastImpact = style;
		return true;
	}

	/** 届いた中身を覚え、横に2画素で、時計回りに 90 度回す向きの画像を返す。 */
	@Override
	public byte[] decodeImage(byte[] data, int[] size, int max) {
		decoded = new String(data, StandardCharsets.UTF_8);
		size[0] = 2;
		size[1] = 1;
		size[2] = 6;

		return new byte[] {1, 2, 3, (byte) 255, 4, 5, 6, (byte) 255};
	}

	/** 値が同じかを確かめる。 */
	private static void check(String name, Object expected, Object actual) {
		if (!String.valueOf(expected).equals(String.valueOf(actual))) {
			throw new AssertionError(name + ": " + expected + " ではなく " + actual);
		}
	}

	/** すべての確認を行う。 */
	public static void main(String[] arguments) {
		try {
			if (arguments.length == 2) {
				new JniTest().runsPackage(Files.readAllBytes(Paths.get(arguments[0])),
						Files.readAllBytes(Paths.get(arguments[1])));
				return;
			}

			new JniTest().rejectsBadMetrics();
			new JniTest().ignoresUnknownHost();
			new JniTest().runsApp(arguments[0]);
		} catch (Throwable error) {
			error.printStackTrace();
			// 通信用のスレッドが残っていると JVM が終わらないので、明示して終える。
			System.exit(1);
		}
	}

	/** 起動できない理由が例外の文になる。 */
	private void rejectsBadMetrics() {
		try {
			Native.create(this, null, new float[16], false, false, "ja-JP");
		} catch (RuntimeException error) {
			check("理由", "画面の大きさが決まっていません", error.getMessage());
			return;
		}

		throw new AssertionError("大きさのない画面で起動した");
	}

	/** 終わったホストへの呼び出しは、何もせずに戻る。 */
	private void ignoresUnknownHost() {
		long id = Native.create(this, null, METRICS, true, true, "en-US");

		check("説明がある", true, Native.status(id).contains("ruvo dev android"));
		Native.destroy(id);
		int[] output = {9, 9, 9, 9, 9, 9, 9, 9, 9};

		Native.takeOutput(id, output);
		check("依頼", 0, output[Native.OUT_FLAGS]);
		check("文字", null, Native.text(id, new int[4]));
		check("説明", null, Native.status(id));
		check("古い読み上げ要素", false, Native.activate(id, 2));
		check("古い入力欄", false, Native.startEditing(id, 2));
		check("古いスライダー", false, Native.adjust(id, 10, true));
		check("古い読み上げ一覧", null, Native.semantics(id));
		check("戻る", false, Native.goBack(id));
		// 画面にない部品への通知は、何もせずに終わる。
		Native.controlText(id, 999, "日本");
		Native.controlFocus(id, 999, true);
		Native.controlFocus(id, 999, false);
		check("部品の上の指", false, Native.takeControl(id, new float[] {1, 0, 0, 0, 50}));
		Native.surface(id, null);
		Native.draw(id);
		Native.destroy(id);
	}

	/** 接続し、届いた画面の入力欄に触れて、日本語と絵文字を入力する。 */
	private void runsApp(String config) throws InterruptedException {
		long id = Native.create(this, config, METRICS, false, false, "ja-JP");

		Native.lifecycle(id, Native.ACTIVE);
		// Android 以外では、空でなければ何でも描画面として扱われる。
		Native.surface(id, this);

		while (Native.status(id) != null) {
			check("サーバーから届く", true, events.tryAcquire(20, TimeUnit.SECONDS));
			Native.receive(id);
		}

		exerciseInput(id);
	}

	/** 同梱アプリの読み込み、不正なデータの拒否、開発接続を使わない起動を確かめる。 */
	private void runsPackage(byte[] script, byte[] resources) {
		try {
			Native.createApp(this, script, new byte[0], METRICS, false, false, "ja-JP");
			throw new AssertionError("空の素材ファイルを受け入れた");
		} catch (RuntimeException error) {
			check("素材のエラー", true, error.getMessage().contains("resources.json"));
		}

		long id = Native.createApp(this, script, resources, METRICS, false, false, "ja-JP");

		Native.lifecycle(id, Native.ACTIVE);
		Native.surface(id, this);
		check("通信の説明なし", null, Native.status(id));
		exerciseInput(id);
		check("通信の通知なし", 0, events.availablePermits());
	}

	/** 架空の座標だけを送り、番号の照合、境界の検査、拒否と正常な値を試す。 */
	private void checkLocation(long id) {
		check("位置ボタンの有無", Boolean.getBoolean("ruvo.location"), Native.activate(id, 8));

		if (!Boolean.getBoolean("ruvo.location")) {
			return;
		}

		checkLabel(id, "prompt");
		check("位置を中止", 1, cancelledLocation);
		check("二度目の測位", true, Native.activate(id, 8));
		check("二回目の番号", 2, location);
		Native.locationResult(id, cancelledLocation, 0, 1, 2, 3, 4);
		Native.locationResult(id, location, 0, 0, Double.NaN, 3, 4);
		checkLabel(id, "io");
		check("三度目の測位", true, Native.activate(id, 8));
		Native.locationResult(id, location, 2, 0, 0, 0, 0);
		checkLabel(id, "denied");
		check("四度目の測位", true, Native.activate(id, 8));
		Native.locationResult(id, location, 4, 0, 0, 0, 0);
		checkLabel(id, "timeout");
		check("五度目の測位", true, Native.activate(id, 8));
		Native.locationResult(id, location, 0, 12.346, -45.676, 20, 123);
		Native.locationResult(id, location, 2, 0, 0, 0, 0);
		checkLabel(id, "12.35/-45.68/20/123");
	}

	/** 合成画像と異常な寸法を順に送り、重複した結果と中止済みの結果が混ざらないか試す。 */
	private void checkCapture(long id) {
		check("撮影ボタンの有無", Boolean.getBoolean("ruvo.camera"), Native.activate(id, 6));

		if (!Boolean.getBoolean("ruvo.camera")) {
			return;
		}

		check("撮影を中止", 1, stopped);
		check("再度撮影", true, Native.activate(id, 6));
		check("二回目の番号", 2, capture);
		Native.captureResult(id, stopped, 0, 1, 1, new byte[4]);
		Native.captureResult(id, capture, 0, 640, 641, new byte[0]);
		checkLabel(id, "too_large");
		check("三回目の撮影", true, Native.activate(id, 6));
		Native.captureResult(id, capture, 0, 2, 1, new byte[7]);
		checkLabel(id, "corrupt");
		check("四回目の撮影", true, Native.activate(id, 6));
		Native.captureResult(id, capture, 1, 0, 0, null);
		checkLabel(id, "cancelled");
		check("五回目の撮影", true, Native.activate(id, 6));
		Native.captureResult(id, capture, 0, 2, 1, new byte[8]);
		Native.captureResult(id, capture, 3, 0, 0, null);
		checkLabel(id, "ruvo-photo:5");
	}

	/** 支援技術からスライダーを上げ下げし、アプリが変えた値を読めることを確かめる。 */
	private static void checkSlider(long id) {
		checkLabel(id, "\"role\":\"slider\"");

		check("上げる", true, Native.adjust(id, 10, true));
		checkLabel(id, "\"now\":6");

		check("下げる", true, Native.adjust(id, 10, false));
		checkLabel(id, "\"now\":5");

		check("ボタンは増減できない", false, Native.adjust(id, 4, true));
		check("開閉しない要素は開けない", false, Native.expand(id, 4, true));
	}

	/** 描画後に支援技術から読める文字を検査する。 */
	private static void checkLabel(long id, String label) {
		Native.draw(id);
		check(label, true, Native.semantics(id).contains(label));
	}

	/** 描画、タッチ入力、文字の変換とクリップボードの流れを両モードで共有する。 */
	private void exerciseInput(long id) {
		check("画像の中身", "画像", decoded);
		int[] output = new int[Native.OUTPUT_SIZE];

		Native.takeOutput(id, output);
		check("描画の依頼", true, (output[Native.OUT_FLAGS] & Native.FRAME) != 0);
		Native.draw(id);
		Native.takeOutput(id, output);
		check("描いた後", 0, output[Native.OUT_FLAGS] & Native.FRAME);
		// 横に2画素の画像が、向きを直して縦長になっている。
		check("画像の向き", true, Native.semantics(id).contains(",20.0,40.0]"));
		check("入力欄を読み上げる", true, Native.semantics(id).contains("\"role\":\"textbox\""));
		check("存在しない要素", false, Native.activate(id, 99));
		check("画像は押せない", false, Native.activate(id, 3));
		check("起動時のコピーを防止", null, clipboard);
		check("起動時の触覚を防止", -1, lastImpact);
		check("ボタンを押す", true, Native.activate(id, 4));
		check("アプリからコピー", "日本語🌸", clipboard);
		check("強い触覚", Boolean.getBoolean("ruvo.haptics") ? 2 : -1, lastImpact);

		if (Boolean.getBoolean("ruvo.notifications")) {
			check("中止した照会", 1, cancelled);
			check("通知の番号", 2, notification);
			check("通知の内容", "2光🌸本文", notice);
			Native.notificationResult(id, cancelled, 0);
			Native.notificationResult(id, notification, 3);
		} else {
			check("通知なし", 0, notification);
		}

		checkCapture(id);
		checkLocation(id);

		for (int action = 0; action < 2; action++) {
			int[] header = {action, 0, 0, 0, 0, 0};

			Native.motion(id, header, new int[] {0, 1}, new float[] {2, 400, 800, 20, 20, 1, 0, 0});
		}

		Native.draw(id);
		Native.takeOutput(id, output);
		check("入力の依頼", true, (output[Native.OUT_FLAGS] & Native.INPUT) != 0);
		check("欄の種類", 0, output[Native.OUT_INPUT_KIND]);

		int[] ranges = new int[4];

		Native.composeText(id, "にほん", 1);
		check("変換中", "にほん", Native.text(id, ranges));
		check("変換中の範囲", "3 3 0 3", join(ranges));
		Native.commitText(id, "日本😀", 1);
		check("確定", "日本😀", Native.text(id, ranges));
		check("UTF-16 の範囲", "4 4 -1 -1", join(ranges));
		// KEYCODE_A
		check("キー", true, Native.key(id, 29, 'a', 0, true, 0));
		Native.deleteSurrounding(id, 1, 0, false);
		check("削除", "日本😀", Native.text(id, ranges));

		Native.edit(id, Native.SELECT_ALL);
		Native.edit(id, Native.COPY);
		check("コピー", "日本😀", clipboard);
		clipboard = "貼り付け";
		Native.edit(id, Native.PASTE);
		check("貼り付け", "貼り付け", Native.text(id, ranges));
		check("支援技術から入力欄へ移動", true, Native.activate(id, 2));
		checkSlider(id);
		check("入力欄へ戻る", true, Native.activate(id, 2));
		check("読み上げの値", true, Native.semantics(id).contains("貼り付け"));
		check("ホイール", false, Native.scroll(id, new float[] {1, 1, 0, 1, 64, 64, 2}));
		Native.resize(id, new float[] {800, 400, 2, 0, 0, 0, 0, 100, 1, 0, 0, 0, 0, 0, 0, 0},
				true, false);
		Native.destroy(id);
	}

	/** 範囲を空白でつなぐ。 */
	private static String join(int[] ranges) {
		return ranges[0] + " " + ranges[1] + " " + ranges[2] + " " + ranges[3];
	}
}
