// OS を呼ばず、許可の回答と表示依頼をメモリだけに記録する。
import { DeviceError, task } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { permissionState, validateMessage, validateName } from "velix/notification-data";
import type {
	NotificationMessage, NotificationService, PermissionManager, PermissionName, PermissionState,
} from "velix/notification-data";

export type NotificationMock = {
	permissions: PermissionManager;
	notifications: NotificationService;
	readonly posted: readonly NotificationMessage[];
};

/** 実機の設定に触れず、許可、拒否、選択の保留を再現する。 */
export function createNotificationMock(answer: PermissionState): NotificationMock {
	let current: PermissionState = "prompt";
	const posted: NotificationMessage[] = [];
	const permissions: PermissionManager = {
		/** 通知以外の権限は扱わない。 */
		isAvailable(name: PermissionName): boolean {
			return name === "notifications";
		},
		/** 問い合わせは状態を変更しない。 */
		query(name: PermissionName): DeviceTask<PermissionState> {
			return task<PermissionState>((finish) => {
				validateName(name);
				finish(current);
			});
		},
		/** 初回の許可確認で、指定された結果を返す。 */
		request(name: PermissionName): DeviceTask<PermissionState> {
			return task<PermissionState>((finish) => {
				validateName(name);
				current = permissionState(answer);
				finish(current);
			});
		},
	};
	const notifications: NotificationService = {
		/** この代役自体はすべての環境で使える。 */
		isAvailable: () => true,
		/** 記録には検査を通ったタイトルと本文だけを残す。 */
		show(message: NotificationMessage): DeviceTask<void> {
			return task<void>((finish) => {
				const item = validateMessage(message);

				if (current !== "granted") {
					throw new DeviceError("denied");
				}

				posted.push(item);
				finish();
			});
		},
	};

	return { permissions, notifications, posted };
}
