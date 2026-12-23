// velix/device。OS 固有の設定をアプリの操作に必要な範囲で読み取る。
import { getViewport, onAppEvent } from "velix/app";
import { host } from "velix/operation";

export { DeviceError } from "velix/operation";
export type { DeviceTask, DeviceErrorCode } from "velix/operation";
export type SystemColorScheme = "light" | "dark";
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
