// 位置を求める操作を一回に限り、終了、中止、時間切れで待機を解く。
import { onAppEvent } from "velix/app";
import { DeviceError, deviceError, host, submit, takeGesture, task } from "velix/operation";
import type { DeviceTask, Fail, Finish } from "velix/operation";
import { runtime } from "velix/runtime";
import { geolocation, locate, query } from "velix/location-web";
import { approximate, permissionState } from "velix/location-data";
import type { LocationPermission, LocationService, Position } from "velix/location-data";

type Timer = {
	setTimeout(callback: () => void, delay: number): number;
	clearTimeout(id: number): void;
};
type Start<T> = (finish: Finish<T>, fail: Fail) => void | (() => void);
const clock = globalThis as unknown as Timer;
let pending: DeviceTask<Position> | undefined;
let checking: DeviceTask<LocationPermission> | undefined;

/** ホストが位置取得に対応するかを調べるだけで、測位や許可要求を始めない。 */
function available(): boolean {
	try {
		const info = host()?.hostInfo;

		return info?.name === "web" ? !!geolocation() : info?.location === true;
	} catch {
		return false;
	}
}

/** 許可画面の応答待ちにも上限を設け、途中で例外が起きてもタイマーを残さない。 */
function bounded<T>(limit: number, start: Start<T>): DeviceTask<T> {
	return task<T>((finish, fail) => {
		if (!available()) {
			throw new DeviceError("unavailable");
		}

		let stop: void | (() => void);
		let done = false;
		const timer = clock.setTimeout(() => {
			if (done) {
				return;
			}

			fail(new DeviceError("timeout"));
			cancel();
		}, limit);

		/** 実行中の待機を中止する。 */
		function cancel(): void {
			done = true;
			clock.clearTimeout(timer);
			stop?.();
		}
		/** 遅い応答は捨てて、現在の処理に対応する制限時間だけを解除する。 */
		function settle<R>(complete: Finish<R>): Finish<R> {
			return (value) => {
				if (done) {
					return;
				}

				done = true;
				clock.clearTimeout(timer);
				complete(value);
			};
		}
		const reject = settle(fail);

		try {
			stop = start(settle(finish), reject);
		} catch (error) {
			reject(deviceError(error));
		}

		return cancel;
	});
}

/** ホストが返した値を検査し、応答の本文をエラーやログに含めない。 */
function native<T>(
	method: "query" | "current", read: (value: unknown) => T, finish: Finish<T>, fail: Fail,
): () => void {
	const engine = host();

	if (!engine) {
		throw new DeviceError("unavailable");
	}

	return submit(engine, "location", [method], {
		/** 照会は固定の文字列、座標は上限のある JSON として受け取る。 */
		finish(value) {
			try {
				if (!value || value.length > 512) {
					throw new DeviceError("io");
				}

				finish(read(method === "query" ? value : JSON.parse(value)));
			} catch {
				fail(new DeviceError("io"));
			}
		},
		fail,
	});
}

/** 許可照会と位置の取得を分け、照会の連打で未完了の要求を増やさない。 */
function permission(): DeviceTask<LocationPermission> {
	if (checking) {
		return task(() => { throw new DeviceError("busy"); });
	}

	const request = bounded<LocationPermission>(5_000, (finish, fail) => {
		if (host()?.hostInfo?.name === "web") {
			return query(finish, fail);
		}

		return native("query", permissionState, finish, fail);
	});

	checking = request;
	/** 既に別の照会がある場合は残す。 */
	function done(): void {
		if (checking === request) {
			checking = undefined;
		}
	}
	void request.then(done, done);
	return request;
}

/** 利用者が押した瞬間の操作を一度だけ使う。取得結果は SDK に保存しない。 */
function current(): DeviceTask<Position> {
	if (pending) {
		return task(() => { throw new DeviceError("busy"); });
	}

	const gesture = runtime.gesture;
	const request = bounded<Position>(30_000, (finish, fail) => {
		if (runtime.background) {
			throw new DeviceError("denied");
		}

		takeGesture(gesture, "prompt");

		if (host()?.hostInfo?.name === "web") {
			return locate(finish, fail);
		}

		return native("current", approximate, finish, fail);
	});

	pending = request;
	/** 次の押下で新しい位置を求められるようにする。 */
	function done(): void {
		if (pending === request) {
			pending = undefined;
		}
	}
	void request.then(done, done);
	return request;
}

/** 画面の背面移行と開発中のモジュール差し替えで値を受け取らないようにする。 */
function cleanup(): void {
	pending?.cancel();
	checking?.cancel();
}
onAppEvent("pause", cleanup);
host()?.onDispose?.(cleanup);

export const Location: LocationService = { isAvailable: available, permission, current };
