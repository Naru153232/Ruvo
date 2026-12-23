// state、useState、useEffect と、コンポーネントを呼び出す処理。
import { invalidate, raise, read, runAll, subscribe } from "velix/reactive";
import type { Source } from "velix/reactive";
import { batch, runtime, schedule } from "velix/runtime";
import type { Child } from "velix/jsx-runtime";
import type { Cleanup, EffectCell, Hooks, State, StateCell } from "velix/runtime";

// `key` 引数は compiler が変数名から付け、ファイル編集後の再評価でも state を引き継ぐ。

/** 描画中のコンポーネント。 */
let current: {
	previous: Hooks;
	next: Hooks;
	index: number;
	reloaded: boolean;
	effects: Array<() => void>;
} | null = null;

/** 値の種類。null、配列、日付などは、普通のオブジェクトと区別する。 */
const typeName = (value: unknown) =>
	typeof value === "object" ? Object.prototype.toString.call(value) : typeof value;

/** state の入れ物を作る。 */
function createState(initial: unknown, lazy: boolean): StateCell {
	const source: Source = { version: 0, listeners: new Set() };
	// 関数を遅延初期化とみなすのは useState だけ。state() は値として持つ。
	let value = lazy && typeof initial === "function" ? (initial as () => unknown)() : initial;
	const cell: StateCell = {
		kind: "state",
		initial: typeName(initial),
		/** 状態を計算値・副作用・描画の依存として登録する。 */
		get value() {
			read(source);
			return value;
		},
		/** 値が変わったときだけ、現在の購読先を更新する。 */
		set value(next) {
			if (Object.is(next, value)) {
				return;
			}

			value = next;
			batch(() => {
				if (invalidate(source)) {
					schedule();
				}
			});
		},
		set: (next) => {
			cell.value =
				typeof next === "function" ? (next as (previous: unknown) => unknown)(value) : next;
		},
	};

	return cell;
}

/** 描画中のコンポーネントの state。描画をまたいで保つ。 */
function componentState(initial: unknown, key: string | undefined, lazy = false): StateCell {
	const { previous, next, reloaded } = current!;
	const name = key ?? `#${current!.index++}`;
	const found = previous.get(name);
	const kept = found?.kind === "state" && (!reloaded || found.initial === typeName(initial));
	const cell = kept ? (found as StateCell) : createState(initial, lazy);

	next.set(name, cell);
	return cell;
}

/**
 * コンポーネント内でもファイル直下でも宣言できる state。`.value` を読み書きする。
 * オブジェクトの中身を変えるだけでは描き直さない。
 */
export function state<T>(initial: T, key?: string): State<T> {
	if (current) {
		return componentState(initial, key) as State<T>;
	}

	if (key !== undefined) {
		runtime.engine?.useStateKey?.(key);
	}

	const found = key === undefined ? undefined : runtime.states.get(key);

	if (found && found.initial === typeName(initial)) {
		return found as State<T>;
	}

	const cell = createState(initial, false);

	if (key !== undefined) {
		runtime.states.set(key, cell);
	}

	return cell as State<T>;
}

/** コンポーネント内の state と更新関数。 */
export function useState<T>(
	initial: T | (() => T),
	key?: string,
): [T, (next: T | ((previous: T) => T)) => void] {
	if (!current) {
		throw new Error("velix: hooks can only be called while a component renders");
	}

	const cell = componentState(initial, key, true);

	return [cell.value as T, cell.set as (next: T | ((previous: T) => T)) => void];
}

/** 描画の後に実行し、依存が変われば片付けてやり直す。 */
export function useEffect(effect: () => Cleanup, deps?: unknown[]): void {
	if (!current) {
		throw new Error("velix: hooks can only be called while a component renders");
	}

	const name = `#${current.index++}`;
	const found = current.reloaded ? undefined : current.previous.get(name);
	const cell: EffectCell =
		found?.kind === "effect"
			? found
			: { kind: "effect", ran: false, deps: undefined, cleanup: undefined };

	current.next.set(name, cell);
	const unchanged =
		cell.ran &&
		deps &&
		cell.deps &&
		deps.length === cell.deps.length &&
		deps.every((d, i) => Object.is(d, cell.deps![i]));

	if (unchanged) {
		return;
	}

	current.effects.push(() => {
		const errors: unknown[] = [];
		const cleanup = cell.cleanup;

		cell.cleanup = undefined;
		cell.ran = true;
		cell.deps = deps;

		runAll([() => cleanup?.(), () => { cell.cleanup = effect(); }], errors);
		raise(errors);
	});
}

/** コンポーネントを呼び出し、結果とその hooks を返す。 */
export function runComponent(
	component: (props: any) => Child,
	props: unknown,
	previous: Hooks,
	reloaded: boolean,
	effects: Array<() => void>,
): { rendered: Child; hooks: Hooks } {
	const hooks: Hooks = new Map();
	const outer = current;

	current = { previous, next: hooks, index: 0, reloaded, effects };

	try {
		return { rendered: component(props), hooks };
	} finally {
		current = outer;
	}
}


/**
 * 読み取った状態が変わるたびに副作用を実行する。戻り値で購読を解除できる。
 * コンポーネント内では描画に成功してから購読し、破棄時にも解除する。
 */
export function effect(work: () => Cleanup): () => void {
	let stop: (() => void) | undefined;
	let stopped = false;

	/** 初回の副作用で状態を変更した場合も更新回数を制限する。 */
	function start(): () => void {
		if (!stopped) {
			try {
				batch(() => { stop = subscribe(work); });
			} catch (error) {
				stop?.();
				throw error;
			}
		}

		return () => stop?.();
	}

	if (current) {
		useEffect(start, [work]);
	} else {
		const cleanup = start();

		if (!runtime.busy) {
			runtime.engine?.onDispose?.(cleanup);
		}
	}

	return () => {
		stopped = true;
		stop?.();
	};
}
