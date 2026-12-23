// velix/files。アプリ内の短い下書きなどを UTF-8 のテキストファイルとして保存する。
import { DeviceError, deviceError, host, submit, task } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { memory, names, validate, writeMethod } from "velix/file-data";
import type { Request, WriteOptions } from "velix/file-data";
import { available, perform } from "velix/file-web";

export { DeviceError } from "velix/operation";
export type { DeviceErrorCode, DeviceTask } from "velix/operation";
export type { WriteOptions } from "velix/file-data";

export type TextFileSystem = {
	isAvailable(): boolean;
	list(): DeviceTask<string[]>;
	readText(name: string): DeviceTask<string | null>;
	writeText(name: string, text: string, options?: WriteOptions): DeviceTask<void>;
	remove(name: string): DeviceTask<void>;
};

/** ネイティブ、ブラウザ、テストの実行先を選び、結果を API の型に統一する。 */
function create(mock?: Map<string, string>): TextFileSystem {
	/** 保存先の確認と実際の操作は、引数と中止の検査を通ってから行う。 */
	function execute<T>(
		op: Request, result: (data: string | null) => T,
	): DeviceTask<T> {
		return task<T>((finish, fail) => {
			validate(op);
			/** 遅れて届いた応答に異常があっても、呼び出した Promise は必ず完了させる。 */
			function receive(value: string | null): void {
				try {
					finish(result(value));
				} catch (error) {
					fail(deviceError(error));
				}
			}

			if (mock) {
				return receive(memory(mock, op));
			}

			const engine = host();

			if (engine?.hostInfo?.name === "web") {
				return perform(engine.storageScope, op, receive, fail);
			}

			if (!engine?.hostInfo?.files) {
				throw new DeviceError("unavailable");
			}

			return submit(engine, "storage", op, { finish: receive, fail });
		});
	}
	return {
		/** 操作自体が提供されているか。OS が書き込みを許すかは実行時に分かる。 */
		isAvailable(): boolean {
			if (mock) {
				return true;
			}

			const info = host()?.hostInfo;

			return info?.name === "web" ? available() : !!info?.files;
		},
		/** UTF-16 の順に並べた表示名を新しい配列で返す。 */
		list: () => execute(["listFiles"], names),
		/** 未作成のときは null。空のファイルは空文字列。 */
		readText: (name) => execute(["readText", name], (value) => value),
		/** 既定では新規作成のみ。同名ファイルの更新には overwrite を指定する。 */
		writeText(name, text, options) {
			const method = writeMethod(options);

			if (!method) {
				return task<void>(() => { throw new DeviceError("invalid"); });
			}

			return execute([method, name, text], () => undefined);
		},
		/** 既に存在しない場合も成功とする。 */
		remove: (name) => execute(["removeFile", name], () => undefined),
	};
}

/** アプリ専用の保存領域。端末上の任意のパスを渡すことはできない。 */
export const FileSystem: TextFileSystem = create();

/** 実際のファイルを作らず、インスタンス単位で独立した内容を持つ。 */
export function createMemoryFileSystem(): TextFileSystem {
	return create(new Map());
}
