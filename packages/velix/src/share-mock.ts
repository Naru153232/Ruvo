// テスト用の共有。OS の画面を開かず、渡された内容を記録用の関数に送る。
import { DeviceError, task } from "velix/operation";
import type { DeviceErrorCode, DeviceTask } from "velix/operation";
import { prepareShare } from "velix/share-data";
import type { PreparedShare, ShareContent, ShareService } from "velix/share-data";

/** 内容を受け取る関数を渡す。エラーの名前を返すと、その理由で失敗する。 */
export function createShareMock(
	receive: (content: PreparedShare) => void | DeviceErrorCode,
): ShareService {
	return {
		/** 代役はいつでも使える。 */
		isAvailable(): boolean {
			return true;
		},
		/** 内容の検査と、完了前の中止は実際と同じ。 */
		open(content: ShareContent): DeviceTask<void> {
			return task<void>((finish) => {
				const failure = receive(prepareShare(content));

				if (typeof failure === "string") {
					throw new DeviceError(failure);
				}

				finish();
			});
		},
	};
}
