/** 位置の検査に使う、前面かどうかだけを持つビューの代役。 */
package dev.velix.shell;

/** 本物の VelixView から、測位が使う部分だけを取り出した形。 */
final class VelixView {
	/** 本物と同じ、測位の窓口。 */
	interface Positioning {
		/** 構成と OS を調べる。 */
		boolean available();

		/** 現在の許可を返す。 */
		int permission();

		/** 一回の測位を予約する。 */
		boolean start(long token);

		/** 測位を取り消す。 */
		void cancel(long token);

		/** 許可画面の結果を受け取る。 */
		boolean receive(int code, String[] permissions, int[] results);

		/** 操作可能に戻ったことを受け取る。 */
		void resume();

		/** 画面の終わりを受け取る。 */
		void close();
	}

	boolean active = true;

	/** 前面で操作できるかを返す。 */
	boolean activeForLocation() {
		return active;
	}

	/** 動いているホストの番号を返す。 */
	long hostId() {
		return 1;
	}

	/** 反映するものはない。 */
	void flush() {}
}
