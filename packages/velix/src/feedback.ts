// velix/feedback。短い通知と確認の画面を、イベントの処理から呼び出して表示する。
// 表示する場所として、画面の root に `<FeedbackHost />` を一つ置く。
import { jsx } from "velix/jsx-runtime";
import { builtinLabel } from "velix/locale";
import { untracked } from "velix/reactive";
import type { Component, VNode } from "velix/jsx-runtime";
import { Dialog } from "velix/overlay";
import { state, useEffect } from "velix/state";

export type ToastOptions = {
	/** 表示する時間(ミリ秒)。省略すると 3000。 */
	duration?: number;
};

export type AlertOptions = {
	title: string;
	message?: string;
	/** 進むボタンの文字。省略すると `OK`。 */
	okLabel?: string;
};

export type ConfirmOptions = AlertOptions & {
	/** やめるボタンの文字。省略すると `キャンセル`。 */
	cancelLabel?: string;
};

type Toast = { id: number; message: string; duration: number };
type Question = ConfirmOptions & { id: number; cancel: boolean; answer(ok: boolean): void };

const toasts = state<readonly Toast[]>([]);
const questions = state<readonly Question[]>([]);
let nextId = 1;

/** 下の端に短い通知を出す。順番に一つずつ表示する。 */
export function showToast(message: string, options: ToastOptions = {}): void {
	const toast = { id: nextId++, message, duration: options.duration ?? 3000 };

	untracked(() => { toasts.value = [...toasts.value, toast]; });
}

/** 確認の画面を順番待ちに加える。 */
function ask(options: ConfirmOptions, cancel: boolean): Promise<boolean> {
	return new Promise((answer) => {
		untracked(() => {
			questions.value = [...questions.value, { ...options, id: nextId++, cancel, answer }];
		});
	});
}

/** 伝えるだけの画面を出し、閉じられるまで待つ。 */
export async function alertDialog(options: AlertOptions): Promise<void> {
	await ask(options, false);
}

/** 進むかやめるかを尋ねる。背景、Escape、戻る操作は false。 */
export function confirmDialog(options: ConfirmOptions): Promise<boolean> {
	return ask(options, true);
}

// DOM の型がないアプリの型検査でも使えるように、必要な関数だけを宣言する。
const clock = globalThis as unknown as {
	setTimeout(callback: () => void, delay: number): number;
	clearTimeout(id: number): void;
};

/** 表示中の画面に答えて、次の画面に進む。 */
function answer(question: Question, ok: boolean): void {
	if (questions.value[0] !== question) {
		return;
	}

	questions.value = questions.value.slice(1);
	question.answer(ok);
}

/** 通知を一つ表示し、時間が来たら消す。 */
const ToastView: Component<{ toast: Toast }> = ({ toast }) => {
	useEffect(() => {
		const timer = clock.setTimeout(() => {
			toasts.value = toasts.value.filter((item) => item.id !== toast.id);
		}, toast.duration);

		return () => clock.clearTimeout(timer);
	}, [toast.id]);

	return jsx("view", {
		class: "velix-toast",
		role: "status",
		"aria-live": "polite",
		children: jsx("text", { children: toast.message }),
	});
};

/** 確認の画面を作る。 */
function dialog(question: Question): VNode {
	const button = (label: string, ok: boolean): VNode =>
		jsx("button", { onPress: () => answer(question, ok), children: label });

	return jsx(Dialog, {
		visible: true,
		onClose: () => answer(question, false),
		"aria-label": question.title,
		children: [
			jsx("text", { role: "heading", weight: "bold", children: question.title }),
			question.message ? jsx("text", { children: question.message }) : null,
			jsx("view", {
				class: "velix-dialog-actions",
				children: [
					question.cancel ? button(question.cancelLabel ?? builtinLabel("cancel"), false) : null,
					button(question.okLabel ?? "OK", true),
				],
			}),
		],
	}, question.id);
}

/** 通知と確認の画面を表示する。画面の外枠の中に一つだけ置く。 */
export const FeedbackHost: Component = () => {
	const toast = toasts.value[0];
	const question = questions.value[0];

	return jsx("view", {
		class: "velix-feedback",
		children: [
			toast ? jsx(ToastView, { toast }, toast.id) : null,
			question ? dialog(question) : null,
		],
	});
};
