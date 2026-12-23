/**
 * 開発サーバーの接続先とトークンを受け取る。
 *
 * 主な機能
 * - URL のフラグメントの読み取りと検証
 * - 再読み込みに備えた保存
 * - アドレス欄からのトークンの除去
 */

const STORAGE_KEY = "velix.dev";
const LOOPBACK_HOSTS = new Set(["127.0.0.1", "localhost", "[::1]"]);

/** @typedef {{ url: string, token: string }} DevSettings */

/**
 * 接続してよい WebSocket の URL かを調べる。
 *
 * 接続先から届くコードをそのまま実行するため、このマシンか、ページを配信した相手に限る。
 *
 * @param {string} url 接続先
 * @param {string} pageHost ページのホスト名
 * @returns {boolean} 接続してよければ true
 */
export function isAllowedUrl(url, pageHost) {
	try {
		const { protocol, hostname } = new URL(url);
		const isSocket = protocol === "ws:" || protocol === "wss:";
		return isSocket && (LOOPBACK_HOSTS.has(hostname) || hostname === pageHost);
	} catch {
		return false;
	}
}

/**
 * `#url=…&token=…` を読む。
 *
 * @param {string} hash `location.hash` の値
 * @param {string} pageHost ページのホスト名
 * @returns {DevSettings | null} 値が欠けるか、許可しない接続先なら null
 */
export function parseFragment(hash, pageHost) {
	const params = new URLSearchParams(hash.replace(/^#/, ""));
	const url = params.get("url");
	const token = params.get("token");
	return url && token && isAllowedUrl(url, pageHost) ? { url, token } : null;
}

/**
 * フラグメント、なければ同じタブに保存した値から接続設定を得る。
 *
 * フラグメントを読んだときは保存したうえで、アドレス欄と履歴から取り除く。
 *
 * @returns {DevSettings | null} どちらにもなければ null
 */
export function loadSettings() {
	const given = parseFragment(location.hash, location.hostname);
	if (given) {
		sessionStorage.setItem(STORAGE_KEY, JSON.stringify(given));
		history.replaceState(history.state, "", location.pathname + location.search);
		return given;
	}
	const saved = JSON.parse(sessionStorage.getItem(STORAGE_KEY) ?? "null");
	return saved && isAllowedUrl(saved.url, location.hostname) ? saved : null;
}
