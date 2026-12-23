// ローカル通知の型と、テスト用の実装でも共有する入力検査。
import { byteLength, DeviceError } from "velix/operation";
import type { DeviceTask } from "velix/operation";

export type PermissionName = "notifications";
export type PermissionState = "granted" | "denied" | "prompt";
export type NotificationMessage = Readonly<{ title: string; body?: string }>;

export interface PermissionManager {
	/** OS の確認画面を開かずに対応状況を調べる。 */
	isAvailable(name: PermissionName): boolean;
	/** 現在の許可状態を問い合わせる。 */
	query(name: PermissionName): DeviceTask<PermissionState>;
	/** 利用者の操作に応じて許可を求める。 */
	request(name: PermissionName): DeviceTask<PermissionState>;
}

export interface NotificationService {
	/** 端末の通知 API が使えるかを調べる。 */
	isAvailable(): boolean;
	/** 許可を得ている場合だけ、通知を一件投稿する。 */
	show(message: NotificationMessage): DeviceTask<void>;
}

/** 将来ほかの権限を増やしても未知の名前を通知の許可として扱わない。 */
export function validateName(name: unknown): void {
	if (name !== "notifications") {
		throw new DeviceError("invalid");
	}
}

/** ホストから渡った状態を検証してからアプリに返す。 */
export function permissionState(value: unknown): PermissionState {
	if (value === "prompt" || value === "granted" || value === "denied") {
		return value;
	}

	throw new DeviceError("io");
}

/** タイトルは一行、本文は改行を許す。NUL や制御文字を OS に渡さない。 */
export function validateMessage(value: unknown): Required<NotificationMessage> {
	if (!value || typeof value !== "object" || Array.isArray(value)) {
		throw new DeviceError("invalid");
	}

	const { title, body = "" } = value as Record<string, unknown>;

	if (typeof title !== "string" || typeof body !== "string") {
		throw new DeviceError("invalid");
	}

	if (byteLength(title, 256) > 256 || byteLength(body, 1024) > 1024) {
		throw new DeviceError("too_large");
	}

	if (!title.trim() || /[\x00-\x1f\x7f\u2028\u2029]/.test(title)
		|| /[\x00-\x09\x0b-\x1f\x7f]/.test(body)) {
		throw new DeviceError("invalid");
	}

	return { title, body };
}
