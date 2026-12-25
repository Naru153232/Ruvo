/** 位置の検査に使う、架空の座標。 */
package android.location;

/** 緯度と経度が読まれた回数を数える。 */
public final class Location {
	/** 緯度か経度が読まれた回数。 */
	public int reads;

	/** 水平精度を持つか。 */
	public boolean accurate = true;

	/** 水平精度の有無を返す。 */
	public boolean hasAccuracy() {
		return accurate;
	}

	/** 架空の緯度を返す。 */
	public double getLatitude() {
		reads++;

		return 12.346;
	}

	/** 架空の経度を返す。 */
	public double getLongitude() {
		reads++;

		return -45.676;
	}

	/** 架空の精度を返す。 */
	public float getAccuracy() {
		return 20;
	}

	/** 架空の時刻を返す。 */
	public long getTime() {
		return 123;
	}
}
