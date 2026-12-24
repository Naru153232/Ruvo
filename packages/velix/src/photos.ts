// 写真ライブラリへの保存と、OS の写真選択画面 (iOS)。
import { callNative, nativeAvailable, promptNative } from "velix/native";
import type { DeviceTask } from "velix/operation";

export type PhotoPermission = "notDetermined" | "restricted" | "denied" | "authorized" | "limited";
/** addOnly は保存だけの許可。 */
export type PhotoAccess = "readWrite" | "addOnly";

/** 選ばれた画像。JPEG に変換し、長辺を maxDimension 以下に縮めてある。 */
export type PickedPhoto = {
	name: string;
	type: "image/jpeg";
	originalWidth: number;
	originalHeight: number;
	/** base64。 */
	data: string;
};

export const Photos = {
	isAvailable: (): boolean => nativeAvailable("photos"),
	status: (access: PhotoAccess = "readWrite"): DeviceTask<PhotoPermission> =>
		callNative("photos", "status", { access }),
	requestAccess: (access: PhotoAccess = "readWrite"): DeviceTask<PhotoPermission> =>
		callNative("photos", "requestAccess", { access }),
	/** base64 の画像か動画を写真に保存する。保存だけの許可で足りる。 */
	save: (data: string, options: { kind?: "image" | "video"; extension?: string } = {}): DeviceTask<{ id: string | null }> =>
		callNative("photos", "save", { data, ...options }),
	/**
	 * OS の選択画面で画像を選んでもらう。許可は要らず、選んだものだけが渡る。押下の中で呼ぶ。
	 * limit は 1 から 10 (0 は無制限)。合計はおよそ 2.8 MB まで。
	 */
	pick: (options: { limit?: number; maxDimension?: number; quality?: number } = {}): DeviceTask<PickedPhoto[]> =>
		promptNative("photos", "pick", options),
};
