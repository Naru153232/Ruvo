/**
 * 検証用のスクリプトから Chromium を操作する。追加のパッケージを使わず、DevTools の通信だけで動かす。
 *
 * 主な機能
 * - 一時的な設定での起動と、終了時の片付け
 * - ページ内の式の評価と、条件が成り立つまでの待機
 * - キーと指の操作
 */
import { spawn } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const TIMEOUT = 10_000;
const INTERVAL = 50;

type Reply = { id?: number; result?: unknown; error?: { message: string } };
type Evaluated = {
	result: { value?: unknown };
	exceptionDetails?: { text: string; exception?: { description?: string } };
};
type Target = { type: string; webSocketDebuggerUrl: string };

/** 開いたページ。 */
export type Page = {
	/** 式を評価する。Promise なら結果を待つ。 */
	evaluate(expression: string): Promise<unknown>;
	/** 式が真になるまで待つ。 */
	waitFor(expression: string): Promise<void>;
	/** キーを押して離す。 */
	press(key: string, code: string, keyCode: number): Promise<void>;
	/** 指の状態を送る。離すときは点を渡さない。 */
	touch(type: "touchStart" | "touchMove" | "touchEnd", x?: number, y?: number): Promise<void>;
};

/** 接続先が書かれるまで待つ。 */
async function readPort(profile: string): Promise<string> {
	const end = Date.now() + TIMEOUT;

	while (Date.now() < end) {
		const text = await readFile(join(profile, "DevToolsActivePort"), "utf8").catch(() => "");
		const port = text.split("\n")[0];

		if (port) {
			return port;
		}

		await sleep(INTERVAL);
	}

	throw new Error("Chromium が時間内に起動しません");
}

/** 命令と応答を番号で結び付ける。 */
async function connect(url: string) {
	const socket = new WebSocket(url);
	const waiting = new Map<number, { resolve: (value: unknown) => void; reject: (error: Error) => void }>();
	let last = 0;

	socket.addEventListener("message", (event) => {
		const reply = JSON.parse(String(event.data)) as Reply;
		const request = waiting.get(reply.id ?? 0);

		if (!request) {
			return;
		}

		waiting.delete(reply.id ?? 0);

		if (reply.error) {
			request.reject(new Error(reply.error.message));
		} else {
			request.resolve(reply.result);
		}
	});
	await new Promise<void>((resolve, reject) => {
		socket.addEventListener("open", () => resolve(), { once: true });
		socket.addEventListener("error", () => reject(new Error("Chromium に接続できません")), { once: true });
	});

	return {
		/** 命令を送り、応答を待つ。 */
		send(method: string, params: Record<string, unknown> = {}): Promise<unknown> {
			last += 1;
			const id = last;

			return new Promise((resolve, reject) => {
				waiting.set(id, { resolve, reject });
				socket.send(JSON.stringify({ id, method, params }));
			});
		},
		/** 通信を終える。 */
		close: () => socket.close(),
	};
}

/**
 * ページを開いて検証し、結果によらずブラウザを終える。
 *
 * 実行ファイルは環境変数 `CHROME` で変えられる。
 */
export async function withPage(url: string, check: (page: Page) => Promise<void>): Promise<void> {
	const profile = await mkdtemp(join(tmpdir(), "velix-web-"));
	const browser = spawn(process.env.CHROME ?? "chromium", [
		"--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`,
		"--no-first-run", "--window-size=400,700", "about:blank",
	], { stdio: "ignore" });
	const exited = new Promise<void>((resolve) => {
		browser.once("exit", () => resolve());
		browser.once("error", () => resolve());
	});

	try {
		const port = await readPort(profile);
		const response = await fetch(`http://127.0.0.1:${port}/json/list`);
		const targets = await response.json() as Target[];
		const target = targets.find((item) => item.type === "page");

		if (!target) {
			throw new Error("Chromium にページがありません");
		}

		const session = await connect(target.webSocketDebuggerUrl);

		/** 式の値を返し、ページ内の例外はそのまま失敗にする。 */
		const evaluate = async (expression: string): Promise<unknown> => {
			const { result, exceptionDetails } = await session.send("Runtime.evaluate", {
				expression, awaitPromise: true, returnByValue: true, userGesture: true,
			}) as Evaluated;

			if (exceptionDetails) {
				throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
			}

			return result.value;
		};

		const page: Page = {
			evaluate,
			async waitFor(expression) {
				const end = Date.now() + TIMEOUT;

				while (!await evaluate(`Boolean(${expression})`)) {
					if (Date.now() > end) {
						throw new Error(`時間内に成り立ちません: ${expression}`);
					}

					await sleep(INTERVAL);
				}
			},
			async press(key, code, keyCode) {
				const event = { key, code, windowsVirtualKeyCode: keyCode };

				await session.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...event });
				await session.send("Input.dispatchKeyEvent", { type: "keyUp", ...event });
			},
			async touch(type, x = 0, y = 0) {
				const touchPoints = type === "touchEnd" ? [] : [{ x, y }];

				await session.send("Input.dispatchTouchEvent", { type, touchPoints });
			},
		};

		try {
			await session.send("Emulation.setTouchEmulationEnabled", { enabled: true });
			await session.send("Page.navigate", { url });
			await page.waitFor("document.querySelector('#velix-accessibility > *')");
			await check(page);
		} finally {
			session.close();
		}
	} finally {
		browser.kill();
		await exited;
		await rm(profile, { recursive: true, force: true, maxRetries: 3 });
	}
}

/** 起動中の `velix dev web` の URL を引数から読む。検証の相手は手元のページに限る。 */
export function localUrl(): string {
	const url = new URL(process.argv[2] ?? "http://127.0.0.1:8080/");

	if (!["127.0.0.1", "localhost", "[::1]"].includes(url.hostname)) {
		throw new Error("手元のページの URL を指定してください");
	}

	return url.href;
}
