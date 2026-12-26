// 端末とアプリの状態 (iOS、Android): 電池、省電力、温度、通信状態、画面の明るさ、アイコン、設定画面。
import { callNative, nativeAvailable, onNativeEvent, promptNative } from "ruvo/native";
import { DeviceError, task } from "ruvo/operation";
import type { DeviceTask } from "ruvo/operation";

export type DeviceInfo = {
	model: string;
	modelIdentifier: string;
	systemName: string;
	systemVersion: string;
	idiom: "phone" | "pad" | "mac" | "tv" | "carPlay" | "unknown";
	locale: string;
	languages: string[];
	timeZone: string;
	isSimulator: boolean;
};
export type AppInfo = { identifier: string; version: string; build: string };
export type Battery = { level: number | null; state: "unknown" | "unplugged" | "charging" | "full" };
export type PowerState = { lowPowerMode: boolean; thermalState: "nominal" | "fair" | "serious" | "critical" | "unknown" };
export type Connectivity = {
	connected: boolean;
	/** 携帯回線やテザリングなど、通信量に料金がかかりうる。 */
	expensive: boolean;
	/** 省データモード。 */
	constrained: boolean;
	interfaces: ("wifi" | "cellular" | "wired")[];
};

/** 変化を受け取り始め、戻り値で止める。 */
function watch<T>(topic: "battery" | "power" | "connectivity", listener: (value: T) => void): () => void {
	const unsubscribe = onNativeEvent<T>("system", topic, listener);

	void callNative("system", "watch", { topic }).catch(() => undefined);
	return () => {
		unsubscribe();
		void callNative("system", "unwatch", { topic }).catch(() => undefined);
	};
}

export type AppIconState = {
	/** この端末とアプリで切り替えられるか。 */
	supported: boolean;
	/** 今の別のアイコンの名前。元のアイコンなら null。 */
	name: string | null;
};

/** 切り替えられない環境では、失敗にせず supported: false を返す。 */
function appIcon(): DeviceTask<AppIconState> {
	const none: AppIconState = { supported: false, name: null };

	if (!nativeAvailable("system")) {
		return task<AppIconState>((finish) => {
			finish(none);
			return () => {};
		});
	}

	const source = callNative<AppIconState>("system", "appIcon");
	// macOS などは、この手続きを持たない。
	const result = source.catch((error) => {
		if (error instanceof DeviceError && (error.code === "unavailable" || error.code === "invalid")) {
			return none;
		}

		throw error;
	});

	return Object.assign(result, { cancel: () => source.cancel() });
}

export const System = {
	isAvailable: (): boolean => nativeAvailable("system"),
	device: (): DeviceTask<DeviceInfo> => callNative("system", "device"),
	app: (): DeviceTask<AppInfo> => callNative("system", "app"),
	battery: (): DeviceTask<Battery> => callNative("system", "battery"),
	power: (): DeviceTask<PowerState> => callNative("system", "power"),
	connectivity: (): DeviceTask<Connectivity> => callNative("system", "connectivity"),
	onBatteryChange: (listener: (value: Battery) => void): (() => void) => watch("battery", listener),
	onPowerChange: (listener: (value: PowerState) => void): (() => void) => watch("power", listener),
	onConnectivityChange: (listener: (value: Connectivity) => void): (() => void) =>
		watch("connectivity", listener),
	/** 0 から 1。 */
	brightness: (): DeviceTask<number> => callNative("system", "brightness"),
	setBrightness: (value: number): DeviceTask<void> => callNative("system", "setBrightness", { value }),
	/** このアプリの設定画面を開く。 */
	openSettings: (): DeviceTask<void> => callNative("system", "openSettings"),
	/** https、mailto、tel、sms、facetime、maps、itms-apps のリンクを OS で開く。押下の中で呼ぶ。 */
	openURL: (url: string): DeviceTask<void> => promptNative("system", "openURL", { url }),
	/** 今のアイコンと、切り替えられるか。iOS と Android 以外は supported が false。 */
	appIcon,
	/** 設定の alternateIcons の名前のアイコンに切り替える。null で元に戻す。 */
	setAppIcon: (name: string | null): DeviceTask<void> => callNative("system", "setAppIcon", { name }),
	/** 自動ロックを止める。Screen.keepAwake と同じ効果。 */
	setIdleTimerDisabled: (disabled: boolean): DeviceTask<void> =>
		callNative("system", "setIdleTimer", { disabled }),
};
