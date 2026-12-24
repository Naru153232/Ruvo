// OS 固有の機能と、アプリ自身のネイティブコードを呼ぶ共通の窓口。各機能のモジュールはこれを型付きで包む。
import { onAppEvent } from "velix/app";
import { jsx } from "velix/jsx-runtime";
import type { Component } from "velix/jsx-runtime";
import { DeviceError, byteLength, host, submit, task } from "velix/operation";
import type { DeviceTask, Fail, Finish } from "velix/operation";
import { prompt } from "velix/prompt";
import { useEffect, useState } from "velix/state";

/** 引数の JSON の上限。Engine の NATIVE_ARGS_BYTES と合わせる。 */
const MAX_ARGS = 64 * 1024;

/** ホストが知らせる、使える機能の名前。 */
export type NativeModuleName =
	| "contacts" | "calendar" | "photos" | "motion" | "liveActivities" | "purchases" | "review"
	| "system" | "background" | "push" | "windows";

/** 続けて届く値。module と name で種類を見分ける。 */
export type NativeEvent<T = unknown> = { module: NativeModuleName; name: string; data: T };

/** この端末とアプリで、その機能を使えるか。Web と開発用アプリでは使えない。 */
export function nativeAvailable(module: NativeModuleName): boolean {
	try {
		return host()?.hostInfo?.native?.includes(module) === true;
	} catch {
		return false;
	}
}

/** 引数を JSON にして大きさを確かめる。 */
function encode(args: unknown): string {
	const text = JSON.stringify(args ?? null);

	if (text === undefined) {
		throw new DeviceError("invalid");
	}

	if (byteLength(text, MAX_ARGS) > MAX_ARGS) {
		throw new DeviceError("too_large");
	}

	return text;
}

/** ホストに渡し、返った JSON を読む。 */
function send<T>(
	module: NativeModuleName, method: string, text: string, finish: Finish<T>, fail: Fail,
): () => void {
	const engine = host();

	if (!engine || !nativeAvailable(module)) {
		throw new DeviceError("unavailable");
	}

	return submit(engine, "service", ["native", module, method, text], {
		finish: (value) => {
			try {
				finish((value === null ? null : JSON.parse(value)) as T);
			} catch {
				fail(new DeviceError("corrupt"));
			}
		},
		fail,
	});
}

/** 画面を開かない手続きを呼ぶ。 */
export function callNative<T>(module: NativeModuleName, method: string, args?: unknown): DeviceTask<T> {
	return task<T>((finish, fail) => send(module, method, encode(args), finish, fail));
}

/** OS の画面を開く手続きを呼ぶ。押下の処理の中で、最初の await より前に呼ぶ。 */
export function promptNative<T>(module: NativeModuleName, method: string, args?: unknown): DeviceTask<T> {
	let text = "";

	return prompt<T>(() => {
		text = encode(args);

		if (!nativeAvailable(module)) {
			throw new DeviceError("unavailable");
		}
	}, (finish, fail) => send(module, method, text, finish, fail));
}

/** 続けて届く値を受け取る。name を省くと、その機能のすべての値。戻り値で解除する。 */
export function onNativeEvent<T = unknown>(
	module: NativeModuleName, name: string | undefined, listener: (data: T, name: string) => void,
): () => void {
	return onAppEvent("native", (event: NativeEvent<T>) => {
		if (event?.module !== module || (name !== undefined && event.name !== name)) {
			return;
		}

		listener(event.data, event.name);
	});
}

/** 日時を、ホストが読むミリ秒にする。 */
export function toMillis(value: Date | number | undefined | null): number | null {
	if (value === undefined || value === null) {
		return null;
	}

	const time = value instanceof Date ? value.getTime() : value;

	if (!Number.isFinite(time)) {
		throw new DeviceError("invalid");
	}

	return time;
}

/** ホストが返したミリ秒を日時にする。 */
export function fromMillis(value: unknown): Date | null {
	return typeof value === "number" ? new Date(value) : null;
}

/** 結果を変換する Promise を、中止できる形のまま返す。 */
export function mapTask<A, B>(source: DeviceTask<A>, map: (value: A) => B): DeviceTask<B> {
	return Object.assign(source.then(map), { cancel: () => source.cancel() });
}

/** アプリのネイティブコードが返したエラー。message は、そのコードが付けた説明。 */
export class NativeCodeError extends Error {
	/** ネイティブ側が付けた説明を、そのまま message にする。 */
	constructor(message: string) {
		super(message);
		this.name = "NativeCodeError";
	}
}

/** アプリのネイティブコードの返事。失敗は説明の文字列で届く。 */
type Outcome = { value?: unknown; error?: string };

/** 返事から値を取り出し、失敗なら例外にする。 */
function unwrap(outcome: Outcome | null): unknown {
	if (typeof outcome?.error === "string") {
		throw new NativeCodeError(outcome.error);
	}

	return outcome?.value;
}

/** コールバックごとに重ならない番号。 */
let lastCallback = 0;

/** アプリのネイティブコードの関数を呼ぶ関数を作る。`./native/名前` の import を変換した結果が使う。 */
export function nativeFunction(
	module: string, method: string,
): (...args: unknown[]) => DeviceTask<unknown> {
	return (...args) => {
		const stops: (() => void)[] = [];
		// 関数の引数は番号にして渡し、ネイティブ側が呼ぶたびに届くイベントで呼び返す。
		const sent = args.map((arg) => {
			if (typeof arg !== "function") {
				return arg;
			}

			const id = ++lastCallback;

			stops.push(onNativeEvent(module as NativeModuleName, `cb${id}`, (value) => arg(value)));
			return { velixCallback: id };
		});
		const stop = () => {
			stops.forEach((end) => end());
		};
		const result = mapTask(
			callNative<Outcome | null>(module as NativeModuleName, method, sent), unwrap,
		);

		// コールバックは、呼び出しが終わるまで受け取る。
		result.then(stop, stop);
		return result;
	};
}

/** アプリのネイティブコードが続けて送る値の受け取り口を作る。 */
export function nativeEvents(
	module: string,
): <T = any>(name: string, listener: (data: T) => void) => () => void {
	return (name, listener) => onNativeEvent(module as NativeModuleName, name, (data) => {
		listener(data as never);
	});
}

/** 表示ごとに重ならない番号。ネイティブ側のイベントがどの表示のものかを見分ける。 */
let lastView = 0;

/** `change` の受け取り口の名前は `onChange`。 */
function handlerName(event: string): string {
	return `on${event.charAt(0).toUpperCase()}${event.slice(1)}`;
}

/**
 * アプリのネイティブの UI 部品を作る。`./native/名前` の import を変換した結果が使う。
 *
 * `style` 以外の属性は、JSON にしてネイティブの部品に渡す。`on...` の関数は、部品が送るイベントを
 * 受け取る。大きさは CSS で決める。この端末に実装がなければ、何も表示しない。
 */
export function nativeView(module: string, events: string[]): Component<any> {
	return (props) => {
		const { style, children, ...rest } = props;
		const [box] = useState(() => ({ instance: ++lastView, handlers: {} as Record<string, unknown> }));
		const data: Record<string, unknown> = {};

		for (const [name, value] of Object.entries(rest)) {
			if (typeof value !== "function") {
				data[name] = value;
			}
		}

		box.handlers = rest;
		useEffect(() => {
			const stops = events.map((name) => onNativeEvent(
				module as NativeModuleName, `v${box.instance}_${name}`, (value) => {
					const handler = box.handlers[handlerName(name)];

					if (typeof handler === "function") {
						handler(value);
					}
				},
			));

			return () => {
				stops.forEach((stop) => stop());
			};
		}, []);

		if (!nativeAvailable(module as NativeModuleName)) {
			return null;
		}

		return jsx("native", {
			style,
			view: module,
			data: encode({ instance: box.instance, props: data }),
		});
	};
}
