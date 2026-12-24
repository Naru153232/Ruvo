// テスト用のファイル選択。OS の画面を開かない。
import { DeviceError, task } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { pickKind, prepareExport } from "velix/file-picker-data";
import type { FilePickerService, PickedFile, PickKind } from "velix/file-picker-data";
import { decodeBase64 } from "velix/file-data";

/** 選ばれる一件を返す関数と、書き出しを受け取る関数を渡す。null は閉じた扱い。 */
export function createFilePickerMock(
	choose: (kind: PickKind) => PickedFile | null,
	receive: (file: PickedFile) => void = () => {},
): FilePickerService {
	return {
		/** 代役はいつでも使える。 */
		isAvailable(): boolean {
			return true;
		},
		/** 種類の検査は実際と同じ。 */
		pick(options): DeviceTask<PickedFile> {
			return task<PickedFile>((finish) => {
				const file = choose(pickKind(options));

				if (!file) {
					throw new DeviceError("cancelled");
				}

				finish(file);
			});
		},
		/** 呼び出した時点の内容を渡す。 */
		save(name, data): DeviceTask<void> {
			return task<void>((finish) => {
				const prepared = prepareExport(name, data);

				receive({ name, data: decodeBase64(prepared.data) });
				finish();
			});
		},
	};
}
