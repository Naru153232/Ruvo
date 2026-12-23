// 依存の自動追跡と計算値のキャッシュ、副作用の購読と解除を管理する。

type Run = () => void;
type Cleanup = void | Run;
export type Source = { version: number; listeners: Set<Run> };
export type Dependencies = Map<Source, number>;
export type Computed<T> = { readonly value: T };

// SDK を再評価しても以前作った状態のアクセサと同じ追跡先・実行待ち集合を使う。
type Graph = { tracking?: Dependencies; pending: Set<Run> };
const host = globalThis as typeof globalThis & { __velixGraph?: Graph };
const graph: Graph = host.__velixGraph ??= { pending: new Set<Run>() };
const { pending } = graph;

/** 処理中に実際に読んだ依存だけを記録し、例外時も親の追跡を復元する。 */
export function observe<T>(work: () => T): { value: T; dependencies: Dependencies } {
	const parent = graph.tracking;
	const dependencies: Dependencies = new Map();
	graph.tracking = dependencies;
	try {
		return { value: work(), dependencies };
	} finally {
		graph.tracking = parent;
	}
}

/** 読み取った時点の世代を記録し、同じ依存を二重登録しない。 */
export function read(source: Source): void {
	const { tracking } = graph;
	if (tracking && !tracking.has(source)) tracking.set(source, source.version);
}

/** 変更を通知する。同時に複数の依存が変わっても、同じ副作用は一度だけ予約する。 */
export function invalidate(source: Source): void {
	source.version++;
	for (const run of source.listeners) pending.add(run);
}

/** 計算後に依存が一つでも変更されたかを調べる。 */
export function stale(dependencies: Dependencies): boolean {
	for (const [source, version] of dependencies) {
		if (source.version !== version) return true;
	}
	return false;
}

/**
 * 読み取り時にだけ再計算する。入れ子の計算値は依存元を親へ渡す。
 * 計算値から状態への一方向参照だけを残し、未使用の計算値を GC 可能にする。
 */
export function computed<T>(evaluate: () => T): Computed<T> {
	let cache: { value: T; dependencies: Dependencies } | undefined;
	let evaluating = false;
	return {
		/** 計算中の自分自身への参照は循環とみなす。 */
		get value(): T {
			if (evaluating) throw new Error("Velix: computed に循環依存があります");
			if (!cache || stale(cache.dependencies)) {
				evaluating = true;
				try {
					cache = observe(evaluate);
				} finally {
					evaluating = false;
				}
			}
			for (const source of cache.dependencies.keys()) read(source);
			return cache.value;
		},
	};
}

/** 変更のあった副作用だけを一巡させる。再予約分は次の巡回で処理する。 */
export function runEffects(): void {
	for (const run of [...pending]) {
		if (pending.delete(run)) run();
	}
}

/** 次の巡回で実行する副作用が残っているか調べる。 */
export function hasEffects(): boolean {
	return pending.size > 0;
}

/** 無限更新を検出した際は、別の操作に予約を持ち越さない。 */
export function cancelEffects(): void {
	pending.clear();
}

/** 副作用を購読し、解除関数を返す。条件分岐の切り替えで使わなくなった依存を外す。 */
export function subscribe(work: () => Cleanup): Run {
	let dependencies: Dependencies = new Map();
	let cleanup: Cleanup;
	let active = true;

	/** 前の購読と後処理を先に片付ける。解除と再評価が重なっても一度だけ実行する。 */
	function release(): void {
		for (const source of dependencies.keys()) source.listeners.delete(run);
		dependencies.clear();
		const previous = cleanup;
		cleanup = undefined;
		previous?.();
	}

	/** 新しい依存を一度だけ購読する。処理中の書き込みも取りこぼさない。 */
	function run(): void {
		release();
		if (!active) return;
		const next = observe(work);
		if (!active) {
			next.value?.();
			return;
		}
		cleanup = next.value;
		dependencies = next.dependencies;
		for (const source of dependencies.keys()) source.listeners.add(run);
		if (stale(dependencies)) pending.add(run);
	}

	run();
	return () => {
		active = false;
		pending.delete(run);
		release();
	};
}
