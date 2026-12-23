// 押下に反応する短い触覚。機器による強さや波形の選択は OS に委ねる。
import { DeviceError, host, submit, task, takeGesture } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { runtime } from "velix/runtime";

export type ImpactStyle = "light" | "medium" | "heavy";

export const Haptics = {
	/** 端末が短い触覚フィードバックを提供するか。 */
	isAvailable(): boolean {
		return !!host()?.hostInfo?.haptics;
	},
	/** ボタンの押下や長押しに応じて OS に触覚フィードバックを依頼する。 */
	impact(style: ImpactStyle): DeviceTask<void> {
		const gesture = runtime.gesture;

		return task<void>((finish, fail) => {
			if (!["light", "medium", "heavy"].includes(style)) {
				throw new DeviceError("invalid");
			}

			const engine = host();

			if (!engine?.hostInfo?.haptics) {
				throw new DeviceError("unavailable");
			}

			takeGesture(gesture, "impact");
			return submit(engine, "device", ["impact", style], { finish: () => finish(), fail });
		});
	},
};
