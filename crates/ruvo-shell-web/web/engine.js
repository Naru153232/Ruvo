/**
 * Web ホストの部品やアプリを待たず、届いた部分から Engine をコンパイルする。
 * このファイルを取り込むだけでは取得を始めない。
 */

/**
 * 画面との接続はホストがそろった後で行う。
 *
 * @param {AbortSignal} signal 起動が中断されたら、残りの取得も止める
 * @param {string | URL} [url] Engine の場所。標準ではこのファイルと同じ場所
 * @returns {Promise<WebAssembly.Module>} インスタンス化する前の Engine
 */
export async function compileEngine(signal, url = new URL("ruvo-shell-web.wasm", import.meta.url)) {
	const response = await fetch(url, { signal });

	if (!response.ok) {
		const message = navigator.language.startsWith("ja")
			? `Engine を取得できません（${response.status}）: ${url}`
			: `Cannot fetch the engine (${response.status}): ${url}`;

		throw new Error(message);
	}

	return WebAssembly.compileStreaming(response);
}
