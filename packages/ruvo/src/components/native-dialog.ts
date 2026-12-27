// OS の警告、操作の一覧、メニューを開く、部品どうしで共通の処理。アプリは直接使わない。
import { onAppEvent } from "ruvo/app";
import { host } from "ruvo/operation";

export type DialogKind = "alert" | "sheet" | "menu";

export type DialogButton = {
	label: string;
	role?: "cancel" | "destructive";
	disabled?: boolean;
	checked?: boolean;
};

export type DialogInput = { value?: string; placeholder?: string; secure?: boolean };

export type DialogRequest = {
	kind: DialogKind;
	title?: string;
	message?: string;
	buttons: readonly DialogButton[];
	cancelable?: boolean;
	input?: DialogInput;
	/** メニューを出す位置。 */
	at?: readonly [number, number];
};

/** 押したボタンの番号と、入力した文字。選ばずに閉じたら `button` は null。 */
export type DialogAnswer = { button: number | null; text: string };

const answers = new Map<number, (answer: DialogAnswer) => void>();

/** この種類を OS が表示できるか。 */
export function hasDialog(kind: DialogKind): boolean {
	return host()?.hostInfo?.dialogs?.[kind] === true;
}

/** OS の表示を開き、答えずに閉じる関数を返す。`answer` は一度だけ、押下と同じ扱いで呼ぶ。 */
export function openDialog(
	request: DialogRequest, answer: (answer: DialogAnswer) => void,
): () => void {
	const engine = host();

	if (!engine) {
		return () => {};
	}

	const id = engine.dialogId = (engine.dialogId ?? 0) + 1;

	answers.set(id, answer);
	engine.commit([["dialog", id, request]]);

	return () => {
		if (answers.delete(id)) {
			engine.commit([["dialog", id, null]]);
		}
	};
}

onAppEvent("dialog", ({ id, button, text }: DialogAnswer & { id: number }) => {
	const answer = answers.get(id);

	answers.delete(id);
	answer?.({ button: button ?? null, text: text ?? "" });
});

/** 開発時の再読み込みで前のコードが捨てられるとき、開いた表示も閉じる。 */
function cleanup(): void {
	for (const id of answers.keys()) {
		host()?.commit([["dialog", id, null]]);
	}

	answers.clear();
}
host()?.onDispose?.(cleanup);
