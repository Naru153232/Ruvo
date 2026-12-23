/**
 * Rust 側から呼ばれる処理を定義する。
 *
 * 主な機能
 * - 開発サーバーから届いたことの通知
 * - クリップボードの読み書き
 * - 画像の読み込み
 */
package dev.velix.shell;

/** Rust 側が使う Android の機能。名前と型は src/bridge.rs の呼び出しと合わせる。 */
interface HostCallbacks {
	/** 開発サーバーから何か届いた。通信用のスレッドから呼ばれる。 */
	void onServerEvent();

	/** このアプリの内部ストレージを返す。外部ストレージの権限は不要。 */
	String storageDirectory();

	/** クリップボードの文字列を返す。なければ null。 */
	String readClipboard();

	/** クリップボードへ文字列を書く。 */
	void writeClipboard(String text);

	/**
	 * 画像ファイルの中身を読む。
	 *
	 * @param size 幅と高さを書き込む、長さ2の配列
	 * @return アルファを乗算済みの RGBA。読めなければ null
	 */
	byte[] decodeImage(byte[] data, int[] size);
}
