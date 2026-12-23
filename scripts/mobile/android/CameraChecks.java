/** 標準カメラを起動せず、検査対象の画像処理と描画を確かめる。 */
package dev.velix.checks;

import android.app.Activity;
import android.app.Instrumentation.ActivityMonitor;
import android.app.Instrumentation.ActivityResult;
import android.content.Intent;
import android.content.IntentFilter;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.provider.MediaStore;
import android.view.PixelCopy;
import android.view.SurfaceView;
import android.view.accessibility.AccessibilityNodeInfo;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;

/** テスト中のアプリが開始するすべての外部画面に、その場で応答を返す。 */
final class CameraChecks extends ActivityMonitor {
	private static final String ACTION = MediaStore.ACTION_IMAGE_CAPTURE;
	private static final int LEFT = 0xff9335e2;
	private static final int RIGHT = 0xff14e457;
	private final VelixChecks test;
	private volatile int calls;
	private volatile boolean invalid;

	/** この起動だけを担当する検査用 Instrumentation を受け取る。 */
	CameraChecks(VelixChecks test) {
		this.test = test;
	}

	/** カメラ、端末の写真、ファイルを一切使わず二色のビットマップを作る。 */
	private Bitmap colors() {
		Bitmap image = Bitmap.createBitmap(800, 400, Bitmap.Config.ARGB_8888);

		image.eraseColor(LEFT);
		Paint paint = new Paint();

		paint.setColor(RIGHT);
		new Canvas(image).drawRect(400, 0, 800, 400, paint);
		return image;
	}

	/** 予期しない Intent も含め、必ず非 null の結果を返して実際の起動を阻止する。 */
	@Override
	public ActivityResult onStartActivity(Intent intent) {
		if (intent == null || !ACTION.equals(intent.getAction()) || intent.getData() != null
				|| intent.getClipData() != null || intent.getExtras() != null
				|| intent.getPackage() != null || intent.getComponent() != null
				|| (intent.getFlags() & (Intent.FLAG_GRANT_WRITE_URI_PERMISSION
						| Intent.FLAG_GRANT_READ_URI_PERMISSION)) != 0) {
			invalid = true;
			return new ActivityResult(Activity.RESULT_CANCELED, null);
		}

		switch (++calls) {
			case 1:
			case 5:
				return new ActivityResult(Activity.RESULT_OK, new Intent().putExtra("data", colors()));
			case 2:
				return new ActivityResult(Activity.RESULT_CANCELED, null);
			case 3:
				return new ActivityResult(Activity.RESULT_OK, new Intent().putExtra("data", "画像ではない"));
			case 4:
				Bitmap wide = Bitmap.createBitmap(4097, 1, Bitmap.Config.ARGB_8888);

				return new ActivityResult(Activity.RESULT_OK, new Intent().putExtra("data", wide));
			default:
				invalid = true;
				return new ActivityResult(Activity.RESULT_CANCELED, null);
		}
	}

	/** テスト用のボタンを一度だけ押す。 */
	private void click(String label) {
		if (!test.visible(label).performAction(AccessibilityNodeInfo.ACTION_CLICK)) {
			throw new AssertionError("押下できません " + label);
		}
	}

	/** 検査アプリ専用の描画面だけを小さく読み取り、左右の色と消去を確認する。 */
	private void pixels(boolean shown) throws Exception {
		long limit = SystemClock.uptimeMillis() + 3000;

		do {
			Bitmap image = Bitmap.createBitmap(120, 180, Bitmap.Config.ARGB_8888);

			try {
				CompletableFuture<Integer> status = new CompletableFuture<>();

				test.main(() -> PixelCopy.request((SurfaceView) test.focused(), image,
						status::complete, new Handler(Looper.getMainLooper())));

				if (status.get(3, TimeUnit.SECONDS) == PixelCopy.SUCCESS && matches(image, shown)) {
					return;
				}
			} finally {
				image.recycle();
			}

			SystemClock.sleep(80);
		} while (SystemClock.uptimeMillis() < limit);

		throw new AssertionError(shown ? "プレビューの左右の色" : "プレビューの消去");
	}

	/** 実際の画面の解像度に依存しないよう、色のついた領域と並び順を調べる。 */
	private boolean matches(Bitmap image, boolean shown) {
		int left = 0;
		int right = 0;

		for (int y = 0; y < image.getHeight(); y++) {
			int start = left;

			for (int x = 0; x < image.getWidth(); x++) {
				int color = image.getPixel(x, y);

				if (color == LEFT) {
					left++;
				}

				if (color == RIGHT) {
					if (left == start) {
						return false;
					}

					right++;
				}
			}
		}

		return shown ? left > 100 && right > 100 : left == 0 && right == 0;
	}

	/** 代役に加えて撮影用のブロックも登録し、このプロセスが終わるまで解除しない。 */
	void exercise() throws Exception {
		test.addMonitor(this);
		ActivityResult stop = new ActivityResult(Activity.RESULT_CANCELED, null);
		ActivityMonitor guard = test.addMonitor(new IntentFilter(ACTION), stop, true);

		if (!guard.isBlocking()) {
			throw new AssertionError("撮影の抑止");
		}

		test.visible("夕暮れの岬");
		click("写真を撮る");
		test.visible("640 × 320");
		pixels(true);

		for (String label : new String[]{"操作を中止しました", "画像を読み取れませんでした",
				"画像のサイズが大きすぎます"}) {
			click("撮り直す");
			test.visible(label);
			test.visible("640 × 320");
			pixels(true);
		}

		click("プレビューを消す");
		test.visible("夕暮れの岬");
		pixels(false);
		click("写真を撮る");
		test.visible("640 × 320");
		pixels(true);

		if (calls != 5 || invalid || guard.getHits() != 0) {
			throw new AssertionError("撮影の要求内容");
		}
	}
}
