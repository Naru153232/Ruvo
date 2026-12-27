// 閉じる動きが終わるまで待つための、部品どうしで共通の時計。アプリは直接使わない。
import { useEffect, useState } from "ruvo/state";

// DOM の型がないアプリの型検査でも使えるように、必要な関数だけを宣言する。
export const clock = globalThis as unknown as {
	setTimeout(callback: () => void, delay: number): number;
	clearTimeout(id: number): void;
};

/** 表示をやめた後も、`delay` ミリ秒だけ残す。閉じる動きを見せる間に使う。 */
export function useLingering(visible: boolean, delay: number): boolean {
	const [shown, setShown] = useState(visible);

	useEffect(() => {
		if (visible) {
			setShown(true);
			return;
		}

		if (!shown) {
			return;
		}

		const timer = clock.setTimeout(() => setShown(false), delay);

		return () => clock.clearTimeout(timer);
	}, [visible]);

	return visible || shown;
}
