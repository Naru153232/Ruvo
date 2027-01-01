/**
 * 配布用の起動処理。ビルドで確定したアプリと素材だけを読み込む。
 */

import { showDiagnostic } from "./diagnostics.js";
import { compileEngine } from "./engine.js";

/**
 * Engine の取得中に素材の本文まで読み終える。
 *
 * @param {AbortSignal} signal 起動の中断を伝える
 * @returns {Promise<string>} 素材とスタイルの JSON
 */
async function loadResources(signal) {
	const response = await fetch(new URL("resources.json", import.meta.url), { signal });

	if (!response.ok) {
		const message = navigator.language.startsWith("ja")
			? `素材を読み込めません（${response.status}）`
			: `Cannot load the assets (${response.status})`;

		throw new Error(message);
	}

	return response.text();
}

/** 読み込みを並行して始め、アプリの登録とホストの準備が両方終わってから起動する。 */
async function start() {
	const loading = new AbortController();

	try {
		const [module, initial, { mount }, { imports }, { openPath }] = await Promise.all([
			compileEngine(loading.signal),
			loadResources(loading.signal),
			import("./surface.js"),
			import("./features.js"),
			import("./entry-path.js"),
			import("./application.js"),
		]);

		openPath();
		await mount(initial, { imports, module });
	} catch (error) {
		loading.abort();
		console.error(error);
		showDiagnostic(String(error));
	}
}

void start();
