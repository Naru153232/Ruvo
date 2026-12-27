/**
 * OS 固有の機能 (ruvo/native) の検証で共通の、代役のホスト。OS には触れない。
 * SDK が送る ["service", id, "native", module, method, args] を記録し、answer の値を返す。
 */
import { runtime } from "../../packages/ruvo/src/core/runtime.ts";

/** 記録した一回の呼び出し。args は JSON を読んだ値。 */
export type NativeCall = { module: string; method: string; args: any };
/** 返す値。error を返すと DeviceError の code として失敗させる。 */
export type Answer = (call: NativeCall) => unknown | { error: string };

export type NativeHost = {
	calls: NativeCall[];
	/** Engine の native_event と同じ形で、続けて届く値を送る。 */
	emit(module: string, name: string, data: unknown): void;
	/** 利用者の押下の中にいる状態にする。 */
	press(): void;
	/** 呼び出しの記録を空にする。 */
	reset(): void;
};

/** 代役のホストを globalThis.__ruvo に置く。modules は使える機能の名前。 */
export function installNativeHost(modules: string[], answer: Answer): NativeHost {
	const calls: NativeCall[] = [];
	const engine: any = {
		hostInfo: { name: "ios", storage: false, native: modules },
		onEvent() {},
		commit(ops: unknown[][]) {
			for (const op of ops) {
				if (op[0] !== "service" || op[2] !== "native") {
					continue;
				}

				const [, id, , module, method, text] = op as [string, number, string, string, string, string];
				const call = { module, method, args: JSON.parse(text) };

				calls.push(call);
				queueMicrotask(() => {
					const result = answer(call) as { error?: string } | undefined;

					if (result && typeof result === "object" && "error" in result && typeof result.error === "string") {
						engine.deviceResult?.({ id, value: null, error: result.error });
					} else {
						engine.deviceResult?.({ id, value: result === undefined ? null : JSON.stringify(result) });
					}
				});
			}
		},
	};

	(globalThis as any).__ruvo = engine;
	return {
		calls,
		emit(module, name, data) {
			for (const listener of [...(runtime.listeners.get("native") ?? [])]) {
				listener({ module, name, data });
			}
		},
		press() {
			runtime.gesture = {};
		},
		reset() {
			calls.length = 0;
		},
	};
}
