/**
 * Rust 側から呼ばれる処理を定義する。
 *
 * 主な機能
 * - 開発サーバーから届いたことの通知
 * - クリップボードの読み書き
 */
package dev.velix.shell;

/** Rust 側が使う Android の機能。名前と型は src/bridge.rs の呼び出しと合わせる。 */
interface HostCallbacks {
	/** 開発サーバーから何か届いた。通信用のスレッドから呼ばれる。 */
	void onServerEvent();

	/** クリップボードの文字列を返す。なければ null。 */
	String readClipboard();

	/** クリップボードへ文字列を書く。 */
	void writeClipboard(String text);
}
