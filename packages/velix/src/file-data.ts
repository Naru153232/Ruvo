// テキストファイルの共通規則。表示名はパスとして解釈せず、大小文字や Unicode の形を保つ。
import { byteLength, DeviceError } from "velix/operation";

export const MAX_FILES = 128;
export const MAX_NAME = 96;
export const MAX_TEXT = 256 * 1024;

export type Request = ["listFiles"] | ["readText", string] | ["removeFile", string]
	| ["writeText" | "overwriteText", string, string];
export type WriteOptions = { overwrite?: boolean };

/** すべての保存先に対して一階層の名前と UTF-8 のバイト上限を適用する。 */
export function validateName(name: string): void {
	if (typeof name !== "string" || !name || name.trim() !== name || name.startsWith(".")
		|| /[\\\/:\u0000-\u001f\u007f-\u009f]/.test(name)) {
		throw new DeviceError("invalid");
	}

	if (byteLength(name, MAX_NAME) > MAX_NAME) {
		throw new DeviceError("too_large");
	}
}

/** 文字列以外の本文は変換せず、名前と本文の両方を保存前に検査する。 */
export function validate(op: Request): void {
	if (op[0] === "listFiles") {
		return;
	}

	validateName(op[1]);

	if (op[0] !== "writeText" && op[0] !== "overwriteText") {
		return;
	}

	if (typeof op[2] !== "string") {
		throw new DeviceError("invalid");
	}

	if (byteLength(op[2], MAX_TEXT) > MAX_TEXT) {
		throw new DeviceError("too_large");
	}
}

/** 呼び出し時の許可を固定する。後から同じオブジェクトを書き換えても上書きを許さない。 */
export function writeMethod(options?: WriteOptions): "writeText" | "overwriteText" | null {
	if (options === undefined) {
		return "writeText";
	}

	try {
		if (!options || typeof options !== "object" || Array.isArray(options)) {
			return null;
		}

		const value = Object.prototype.hasOwnProperty.call(options, "overwrite")
			? options.overwrite : undefined;

		if (value !== undefined && typeof value !== "boolean") {
			return null;
		}

		return value ? "overwriteText" : "writeText";
	} catch {
		return null;
	}
}

/** 不正な一覧や重複があれば、部分的な内容を表示せずに失敗を伝える。 */
export function names(text: string | null): string[] {
	try {
		const result: unknown = text === null ? null : JSON.parse(text);

		if (
			!Array.isArray(result) ||
			result.length > MAX_FILES ||
			new Set(result).size !== result.length
		) {
			throw new DeviceError("corrupt");
		}

		for (const name of result) {
			validateName(name);
		}

		return result.sort();
	} catch {
		throw new DeviceError("corrupt");
	}
}

/** 実際の保存先がなくても同じ上限で読み書きや失敗を試せるようにする。 */
export function memory(data: Map<string, string>, op: Request): string | null {
	if (op[0] === "listFiles") {
		return JSON.stringify([...data.keys()]);
	}

	const name = op[1];

	if (op[0] === "readText") {
		return data.get(name) ?? null;
	}

	if (op[0] === "removeFile") {
		data.delete(name);
	} else {
		if (data.has(name)) {
			if (op[0] !== "overwriteText") {
				throw new DeviceError("exists");
			}
		} else if (data.size >= MAX_FILES) {
			throw new DeviceError("too_large");
		}

		data.set(name, op[2]);
	}

	return null;
}
