// velix/device。OS 固有の設定をアプリの操作に必要な範囲で読み取る。
import { getViewport, onAppEvent } from "velix/app";
import { byteLength, DeviceError, deviceError, host, submit, task } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { runtime } from "velix/runtime";

export { DeviceError } from "velix/operation";
export type { DeviceTask, DeviceErrorCode } from "velix/operation";
export type SystemColorScheme = "light" | "dark";
export type ImpactStyle = "light" | "medium" | "heavy";
export type PlatformName = "macos" | "ios" | "android" | "web" | "headless" | "unknown";

/** 画面の変化から指定された値だけを取り出し、変わったときに通知する。 */
function watch<T>(get: () => T, listener: (value: T) => void): () => void {
	let value = get();
	return onAppEvent("viewport", () => {
		const next = get();
		if (!Object.is(value, next)) {
			value = next;
			listener(next);
		}
	});
}

export const Platform = {
	/** 実行中のホストの種類。個人や端末を識別する値は返さない。 */
	get name(): PlatformName {
		const name = host()?.hostInfo?.name;
		switch (name) {
			case "macos":
			case "ios":
			case "android":
			case "web":
			case "headless":
				return name;
			default:
				return "unknown";
		}
	},
	/** 指定したホストで動作しているかを調べる。 */
	is(name: PlatformName): boolean {
		return Platform.name === name;
	},
};

export const SystemTheme = {
	/** 現在の配色。ホストが提供していなければ明るい配色を返す。 */
	get current(): SystemColorScheme {
		return getViewport().colorScheme ?? "light";
	},
	/** 配色の変更を購読し、解除する関数を返す。 */
	subscribe(listener: (scheme: SystemColorScheme) => void): () => void {
		return watch(() => SystemTheme.current, listener);
	},
};

export const Keyboard = {
	/** 画面下を覆うソフトウェアキーボードの論理ピクセル数。 */
	get height(): number {
		return getViewport().keyboardHeight;
	},
	/** ソフトウェアキーボードによる画面下端の重なりがあるかを調べる。 */
	get visible(): boolean {
		return Keyboard.height > 0;
	},
	/** 重なりの高さが変化したときだけ通知し、解除する関数を返す。 */
	subscribe(listener: (height: number) => void): () => void {
		return watch(() => Keyboard.height, listener);
	},
};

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
	if (browser.isSecureContext === false || typeof clipboard?.writeText !== "function") return;
	return clipboard;
}

/** クリックまたは長押しに対応して要求された操作かを検査する。 */
function action(method: "copy" | "impact", value: string): DeviceTask<void> {
	const gesture = runtime.gesture;
	return task<void>((finish, fail) => {
		if (typeof value !== "string") throw new DeviceError("invalid");
		if (method === "copy") {
			if (value.includes("\0")) throw new DeviceError("invalid");
			if (byteLength(value, 65536) > 65536) throw new DeviceError("too_large");
		} else if (!["light", "medium", "heavy"].includes(value)) {
			throw new DeviceError("invalid");
		}
		const engine = host();
		const info = engine?.hostInfo;
		const web = method === "copy" && info?.name === "web" ? webClipboard() : undefined;
		const available = method === "copy" ? !!web || info?.clipboardWrite : info?.haptics;
		if (!engine || !available) throw new DeviceError("unavailable");
		if (!gesture || gesture[method]) throw new DeviceError("denied");
		gesture[method] = true;
		if (web) {
			const browser = globalThis as unknown as Browser;
			if (browser.navigator?.userActivation?.isActive === false) throw new DeviceError("denied");
			web.writeText(value).then(() => finish(), (error: unknown) => fail(deviceError(error)));
			return;
		}
		return submit(engine, "device", [method, value], { finish: () => finish(), fail });
	});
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
		return action("copy", text);
	},
};

export const Haptics = {
	/** 端末が短い触覚フィードバックを提供するか。 */
	isAvailable(): boolean {
		return !!host()?.hostInfo?.haptics;
	},
	/** ボタンの押下や長押しに応じて OS に触覚フィードバックを依頼する。 */
	impact(style: ImpactStyle): DeviceTask<void> {
		return action("impact", style);
	},
};
