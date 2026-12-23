// 依存の自動追跡と計算値のキャッシュ、副作用の購読と解除を管理する。

type Run = () => void;
type Cleanup = void | Run;
export type Source = { version: number; listeners: Set<Run>; viewers?: Set<Scope> };
export type Dependencies = Map<Source, number>;
/** 画面のうち単独で評価し直せる範囲。コンポーネントごとに一つ持ち、破棄まで使い続ける。 */
export type Scope = { readonly parent: Scope | null; dependencies: Dependencies };
export type Computed<T> = { readonly value: T };

// SDK を再評価しても以前作った状態のアクセサと同じ追跡先・実行待ち集合を使う。
type Graph = { tracking?: Dependencies; pending: Set<Run>; outdated: Set<Scope> };
const host = globalThis as typeof globalThis & { __velixGraph?: Graph };
const graph: Graph = host.__velixGraph ??= {
	pending: new Set<Run>(),
	outdated: new Set<Scope>(),
};
const { pending } = graph;
/** 評価し直す必要がある範囲。描画に失敗した場合は、次の描画まで残す。 */
export const outdated: Set<Scope> = graph.outdated;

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

/**
 * 変更を通知し、画面の評価が必要かを返す。
 * 同時に複数の依存が変わっても、同じ副作用と範囲は一度だけ予約する。
 */
export function invalidate(source: Source): boolean {
	source.version++;

	for (const run of source.listeners) {
		pending.add(run);
	}

	if (!source.viewers?.size) {
		return false;
	}

	for (const scope of source.viewers) {
		outdated.add(scope);
	}

	return true;
}

/** 確定した評価の依存だけを購読する。評価中に変わっていれば、もう一度予約して true を返す。 */
export function watch(scope: Scope, dependencies: Dependencies): boolean {
	for (const source of scope.dependencies.keys()) {
		if (!dependencies.has(source)) {
			source.viewers?.delete(scope);
		}
	}

	for (const source of dependencies.keys()) {
		source.viewers ??= new Set();
		source.viewers.add(scope);
	}

	scope.dependencies = dependencies;

	if (stale(dependencies)) {
		outdated.add(scope);
		return true;
	}

	outdated.delete(scope);
	return false;
}

/** 画面から外れた範囲の購読と予約を取り消す。 */
export function unwatch(scope: Scope): void {
	for (const source of scope.dependencies.keys()) {
		source.viewers?.delete(scope);
	}

	scope.dependencies = new Map();
	outdated.delete(scope);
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
