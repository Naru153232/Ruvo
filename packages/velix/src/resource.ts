// velix/resource。非同期の読み込みを、値、失敗、読み込み中の状態としてコンポーネントで扱う。
import { useEffect, useState } from "velix/state";

export type Resource<T> = {
	/** 最後に成功した値。読み直している間も残す。 */
	readonly data: T | undefined;
	/** 直前の読み込みで投げられた値。成功するか読み直すと undefined。 */
	readonly error: unknown;
	readonly loading: boolean;
	/** 同じ条件で読み直す。 */
	reload(): void;
};

type Status<T> = { data: T | undefined; error: unknown; loading: boolean };

/** 古い読み込みを止める合図。`fetch` などに渡せない環境でも、`aborted` は確認できる。 */
export type LoadSignal = { readonly aborted: boolean };

/**
 * `deps` が変わるたびに読み込む。後から始めた読み込みがあれば、前の結果は捨てる。
 * コンポーネントの中で、毎回同じ順序で呼ぶ。
 */
export function useResource<T>(
	load: (signal: LoadSignal) => Promise<T>,
	deps: readonly unknown[] = [],
): Resource<T> {
	const [status, setStatus] = useState<Status<T>>({
		data: undefined,
		error: undefined,
		loading: true,
	});
	const [version, setVersion] = useState(0);

	useEffect(() => {
		const signal = { aborted: false };

		/** 中止していない読み込みの結果だけを反映する。 */
		async function run(): Promise<void> {
			setStatus((previous) => ({ data: previous.data, error: undefined, loading: true }));

			try {
				const data = await load(signal);

				if (!signal.aborted) {
					setStatus({ data, error: undefined, loading: false });
				}
			} catch (error) {
				if (!signal.aborted) {
					setStatus((previous) => ({ data: previous.data, error, loading: false }));
				}
			}
		}

		void run();

		return () => {
			signal.aborted = true;
		};
	}, [version, ...deps]);

	return {
		data: status.data,
		error: status.error,
		loading: status.loading,
		reload: () => setVersion((previous) => previous + 1),
	};
}
