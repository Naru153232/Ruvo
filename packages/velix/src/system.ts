// 端末とアプリの状態 (iOS): 電池、省電力、温度、通信状態、画面の明るさ、アイコン、設定画面。
import { callNative, nativeAvailable, onNativeEvent, promptNative } from "velix/native";
import type { DeviceTask } from "velix/operation";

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
	appIcon: (): DeviceTask<{ supported: boolean; name: string | null }> => callNative("system", "appIcon"),
	/** Info.plist に登録した別のアイコンに切り替える。null で元に戻す。 */
	setAppIcon: (name: string | null): DeviceTask<void> => callNative("system", "setAppIcon", { name }),
	/** 自動ロックを止める。Screen.keepAwake と同じ効果。 */
	setIdleTimerDisabled: (disabled: boolean): DeviceTask<void> =>
		callNative("system", "setIdleTimer", { disabled }),
};
