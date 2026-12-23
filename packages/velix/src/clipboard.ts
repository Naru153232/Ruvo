// コピー専用の API。ブラウザが書き込みを拒否した場合にも理由を返す。
import { byteLength, DeviceError, deviceError, host, submit, task, takeGesture } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { runtime } from "velix/runtime";

type Browser = {
	isSecureContext?: boolean;
	navigator?: {
		userActivation?: { isActive: boolean };
		clipboard?: { writeText(text: string): Promise<void> };
	};
};

/** DOM の型がないアプリでもブラウザで提供される書き込み機能だけを使う。 */
function webClipboard() {
	const browser = globalThis as unknown as Browser;
	const clipboard = browser.navigator?.clipboard;

	if (browser.isSecureContext === false || typeof clipboard?.writeText !== "function") {
		return;
	}

	return clipboard;
}

export const Clipboard = {
	/** 書き込み機能を確認する。利用者のクリップボードは読み取らない。 */
	isAvailable(): boolean {
		try {
			const info = host()?.hostInfo;

			return info?.name === "web" ? !!webClipboard() : !!info?.clipboardWrite;
		} catch {
			return false;
		}
	},
	/** ボタンを押すなどの操作から文字列を一度だけコピーする。 */
	writeText(text: string): DeviceTask<void> {
		const gesture = runtime.gesture;

		return task<void>((finish, fail) => {
			if (typeof text !== "string" || text.includes("\0")) {
				throw new DeviceError("invalid");
			}

			if (byteLength(text, 65536) > 65536) {
				throw new DeviceError("too_large");
			}

			const engine = host();
			const info = engine?.hostInfo;

			if (info?.name === "web") {
				const web = webClipboard();

				if (!web) {
					throw new DeviceError("unavailable");
				}

				takeGesture(gesture, "copy");
				const browser = globalThis as unknown as Browser;

				if (browser.navigator?.userActivation?.isActive === false) {
					throw new DeviceError("denied");
				}

				web.writeText(text).then(() => finish(), (error: unknown) => fail(deviceError(error)));
				return;
			}

			if (!engine || !info?.clipboardWrite) {
				throw new DeviceError("unavailable");
			}

			takeGesture(gesture, "copy");
			return submit(engine, "device", ["copy", text], { finish: () => finish(), fail });
		});
	},
};
