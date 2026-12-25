/** 位置の検査に使う、中止の依頼を数える代役。 */
package android.os;

/** 中止の合図。 */
public final class CancellationSignal {
	/** 中止された回数。 */
	public int count;

	/** 中止の処理の中で OS が行うこと。 */
	public Runnable onCancel;

	/** 回数を数え、登録された処理をその場で行う。 */
	public void cancel() {
		count++;

		if (onCancel != null) {
			onCancel.run();
		}
	}
}
