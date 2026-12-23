/** 位置の検査に使う、結果を記録するだけの Rust 側の代役。 */
package dev.velix.shell;

import java.util.ArrayList;
import java.util.List;

/** 届いた結果を「番号:種類」の文字にして覚える。 */
final class Native {
	static final List<String> results = new ArrayList<>();

	/** 結果を覚える。座標は 0 でないときだけ加える。 */
	static void locationResult(
			long id,
			long token,
			int code,
			double latitude,
			double longitude,
			double accuracy,
			long timestamp) {
		boolean located = latitude != 0 || longitude != 0;
		String place = located ? ":" + latitude + "/" + longitude : "";

		results.add(token + ":" + code + place);
	}
}
