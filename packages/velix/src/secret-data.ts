// 機密情報の名前と値を、設定より小さな上限で検査する。
import { DeviceError, byteLength } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { validate } from "velix/storage-data";
import type { Request } from "velix/storage-data";

export interface SecretService {
	/** OS が守る保管場所を使えるか。保存の成功は保証しない。 */
	isAvailable(): boolean;
	get(key: string): DeviceTask<string | null>;
	set(key: string, value: string): DeviceTask<void>;
	remove(key: string): DeviceTask<void>;
}

const LIMIT = 8192;

/** 失敗の理由に、名前や値を含めない。 */
export function checkSecret(op: Request): void {
	validate(op);

	if (op.method === "set" && byteLength(op.value, LIMIT) > LIMIT) {
		throw new DeviceError("too_large");
	}
}
