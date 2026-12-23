// 端末内のローカル通知。確認と投稿を分け、アプリの起動だけでは許可を求めない。
import { DeviceError, deviceError, host, submit, takeGesture, task } from "velix/operation";
import type { DeviceTask, Fail, Finish } from "velix/operation";
import { runtime } from "velix/runtime";
import { permissionState, validateMessage, validateName } from "velix/notification-data";
import type {
	NotificationMessage, NotificationService, PermissionManager, PermissionName, PermissionState,
} from "velix/notification-data";

export type {
	NotificationMessage, NotificationService, PermissionManager, PermissionName, PermissionState,
} from "velix/notification-data";

type WebNotifications = {
	new(title: string, options: { body: string; silent: boolean; tag: string }): object;
	readonly permission: string;
	requestPermission(): Promise<string>;
};

type Browser = {
	Notification?: WebNotifications;
	isSecureContext?: boolean;
	navigator?: { userActivation?: { isActive: boolean } };
};

/** 安全な接続で標準の通知 API がある場合に限りブラウザを利用する。 */
function browserNotifications(): WebNotifications | undefined {
	const web = globalThis as unknown as Browser;
	const api = web.Notification;

	if (!web.isSecureContext || typeof api !== "function" || typeof api.requestPermission !== "function") {
		return;
	}

	return api;
}

/** 対応していることと、利用者が通知を許可したことは別々に確認する。 */
function available(): boolean {
	try {
		const info = host()?.hostInfo;

		return info?.name === "web" ? !!browserNotifications() : !!info?.notifications;
	} catch {
		return false;
	}
}

/** ブラウザの「未選択」を共通の状態に変換する。 */
function webState(value: string): PermissionState {
	return permissionState(value === "default" ? "prompt" : value);
}

/** Web ではブラウザが実際に受け取った操作かも確認する。 */
function checkActivation(): void {
	const web = globalThis as unknown as Browser;

	if (web.navigator?.userActivation?.isActive === false) {
		throw new DeviceError("denied");
	}
}

/** 遅れて届く値が不正でも Promise を完了し、処理待ちを残さない。 */
function receive(finish: Finish<PermissionState>, fail: Fail): Finish<string | null> {
	return (value: string | null): void => {
		try {
			finish(permissionState(value));
		} catch (error) {
			fail(deviceError(error));
		}
	};
}

/** 状態の照会はいつでも、許可を求める処理はボタン操作から一度だけ行う。 */
function permission(name: PermissionName, request: boolean): DeviceTask<PermissionState> {
	const gesture = runtime.gesture;

	return task<PermissionState>((finish, fail) => {
		validateName(name);
		const engine = host();

		if (!engine || !available()) {
			throw new DeviceError("unavailable");
		}

		if (request) {
			takeGesture(gesture, "prompt");
		}

		if (engine.hostInfo?.name !== "web") {
			return submit(engine, "notification", [request ? "request" : "query"], {
				finish: receive(finish, fail), fail,
			});
		}

		const api = browserNotifications();

		if (!api) {
			throw new DeviceError("unavailable");
		}

		const current = webState(api.permission);

		if (!request || current !== "prompt") {
			return finish(current);
		}

		checkActivation();
		api.requestPermission().then(webState).then(finish, (error: unknown) => fail(deviceError(error)));
		return undefined;
	});
}

export const Permissions: PermissionManager = {
	/** この名前に対応する許可画面を提供できるかを返す。 */
	isAvailable(name: PermissionName): boolean {
		return name === "notifications" && available();
	},
	/** 確認画面を表示しない。 */
	query(name: PermissionName): DeviceTask<PermissionState> {
		return permission(name, false);
	},
	/** 利用者が拒否した場合も、その状態を呼び出し元へ返す。 */
	request(name: PermissionName): DeviceTask<PermissionState> {
		return permission(name, true);
	},
};

export const Notifications: NotificationService = {
	isAvailable: available,
	/** 権限がないときは通知の投稿を拒否する。許可画面は自動で開かない。 */
	show(message: NotificationMessage): DeviceTask<void> {
		const gesture = runtime.gesture;

		return task<void>((finish, fail) => {
			const { title, body } = validateMessage(message);
			const engine = host();

			if (!engine || !available()) {
				throw new DeviceError("unavailable");
			}

			takeGesture(gesture, "prompt");

			if (engine.hostInfo?.name !== "web") {
				return submit(engine, "notification", ["show", title, body], {
					finish: (value) => value === null ? finish() : fail(new DeviceError("io")), fail,
				});
			}

			checkActivation();
			const api = browserNotifications();

			if (!api) {
				throw new DeviceError("unavailable");
			}

			if (api.permission !== "granted") {
				throw new DeviceError("denied");
			}

			try {
				new api(title, { body, silent: true, tag: "velix.local" });
			} catch (error) {
				if (error instanceof TypeError) {
					throw new DeviceError("unavailable");
				}

				throw error;
			}

			return finish();
		});
	},
};
