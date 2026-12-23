/**
 * 画像ファイルを、Rust 側が描ける画素に直す。
 *
 * 主な機能
 * - OS が対応する形式（PNG、JPEG、WebP など）の読み込み
 * - メモリを使い切る大きさの画像の拒否
 */
package dev.velix.shell;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.ColorSpace;
import java.nio.ByteBuffer;

/** 画像を画素の配列に直す。 */
final class ImageReader {
	/** 読む画素の数の上限。1画素に4バイト使うので、約130 MB に当たる。 */
	private static final long MAX_PIXELS = 1L << 25;

	/** 1画素のバイト数。 */
	private static final int PIXEL = 4;

	/** 作らせない。 */
	private ImageReader() {}

	/** 画像を読み、大きさを size に書く。読めないか、大きすぎれば null。 */
	static byte[] read(byte[] data, int[] size) {
		BitmapFactory.Options options = new BitmapFactory.Options();
		options.inJustDecodeBounds = true;
		BitmapFactory.decodeByteArray(data, 0, data.length, options);
		long pixels = (long) options.outWidth * options.outHeight;
		if (options.outWidth <= 0 || options.outHeight <= 0 || pixels > MAX_PIXELS) {
			return null;
		}
		options.inJustDecodeBounds = false;
		options.inScaled = false;
		// この形式のメモリの並びは、名前と違って RGBA で、アルファは乗算済みになる。
		options.inPreferredConfig = Bitmap.Config.ARGB_8888;
		options.inPreferredColorSpace = ColorSpace.get(ColorSpace.Named.SRGB);
		Bitmap bitmap = BitmapFactory.decodeByteArray(data, 0, data.length, options);
		if (bitmap == null) {
			return null;
		}
		try {
			int width = bitmap.getWidth();
			int height = bitmap.getHeight();
			if (bitmap.getConfig() != Bitmap.Config.ARGB_8888
					|| bitmap.getRowBytes() != width * PIXEL) {
				return null;
			}
			size[0] = width;
			size[1] = height;
			byte[] result = new byte[width * height * PIXEL];
			bitmap.copyPixelsToBuffer(ByteBuffer.wrap(result));
			return result;
		} finally {
			bitmap.recycle();
		}
	}
}
