// 仮想ツリーを前回と比べ、差分を commit の ops にする。
import { Fragment } from "velix/jsx-runtime";
import { motionCleanup } from "velix/animation";
import type { Child, VNode } from "velix/jsx-runtime";
import { observe, stale as changedWhileRendering } from "velix/reactive";
import { diffProps } from "velix/props";
import { runtime, setFlush } from "velix/runtime";
import type { Hooks, Instance, Pass } from "velix/runtime";
import { runComponent } from "velix/state";

/** ツリー全体を描き、差分を commit する。コンポーネントが例外を出せば何も変えない。 */
export function flush(): void {
	runtime.dirty = false;
	const pass: Pass = { ops: [], effects: [], cleanups: [] };
	const old = runtime.tree;
	const { value: tree, dependencies } = observe(() => reconcile(pass, old, runtime.element));
	const roots = hostIds(tree);
	if (roots.length !== 1) throw new Error("velix: render() needs a single element at the root");
	if (!old || hostIds(old)[0] !== roots[0]) {
		pass.ops.push(["root", roots[0]]);
		const stale = old && hostIds(old)[0];
		// root を自分で差し替えたコンポーネントは、古い root を削除済み。
		if (stale && !pass.ops.some((op) => op[0] === "remove" && op[1] === stale))
			pass.ops.push(["remove", stale]);
	}
	if (old && !sameKind(old, toVNode(runtime.element))) collectCleanups(pass, old);
	if (pass.ops.length) runtime.engine!.commit(pass.ops);
	runtime.tree = tree;
	runtime.dependencies = dependencies;
	if (changedWhileRendering(dependencies)) runtime.dirty = true;
	pass.cleanups.forEach((run) => run());
	pass.effects.forEach((run) => run());
}

/** 子の指定を要素、文字列、空のいずれかにする。 */
function toVNode(child: Child): VNode | string | null {
	if (child === null || child === undefined || typeof child === "boolean") return null;
	if (typeof child === "string" || typeof child === "number") return String(child);
	// 配列は 1 つの枠として扱い、長さが変わっても兄弟がずれないようにする。
	if (Array.isArray(child)) return { type: Fragment, props: { children: child }, key: null };
	return child;
}

/** モジュールが再評価されても、コンポーネントの同一性は保つ。 */
const identity = (type: unknown) =>
	(typeof type === "function" && (type as { $$velix?: string }).$$velix) || type;

/** 前回のインスタンスを再利用できるか。 */
function sameKind(previous: Instance, node: VNode | string | null): boolean {
	if (node === null) return previous.kind === "empty";
	if (typeof node === "string") return previous.kind === "text";
	return (
		(previous.kind === "host" || previous.kind === "group") &&
		identity(previous.type) === identity(node.type) &&
		previous.key === node.key
	);
}

/** 前回と次の指定を比べてインスタンスを作る。 */
function reconcile(pass: Pass, previous: Instance | null, child: Child): Instance {
	const node = toVNode(child);
	const old = previous && sameKind(previous, node) ? previous : null;

	if (node === null) return { kind: "empty" };

	if (typeof node === "string") {
		if (old?.kind === "text") {
			if (old.text !== node) pass.ops.push(["setText", old.id, node]);
			return { kind: "text", id: old.id, text: node };
		}
		const id = runtime.nextId++;
		pass.ops.push(["text", id, node]);
		return { kind: "text", id, text: node };
	}

	if (typeof node.type !== "string") {
		const before = old?.kind === "group" ? old : null;
		let hooks: Hooks = new Map();
		let rendered: Child[];
		if (node.type === Fragment) {
			rendered = toList(node.props.children);
		} else {
			// 同じ識別子で関数が別物なら、ファイルが編集されている。
			const reloaded = before !== null && before.type !== node.type;
			const component = node.type as (props: any) => Child;
			const run = runComponent(
				component,
				node.props,
				before?.hooks ?? new Map(),
				reloaded,
				pass.effects,
			);
			hooks = run.hooks;
			rendered = [run.rendered];
			// なくなった、または編集前の effect を片付ける。
			for (const [name, hook] of before?.hooks ?? []) {
				if (hook.kind === "effect" && hook.cleanup && hooks.get(name) !== hook)
					pass.cleanups.push(hook.cleanup);
				if (hook.kind === "state" && (reloaded || hooks.get(name) !== hook)) {
					const cancel = motionCleanup(hook);
					if (cancel) pass.cleanups.push(cancel);
				}
			}
		}
		const children = reconcileList(pass, before?.children ?? [], rendered);
		return { kind: "group", type: node.type, key: node.key, hooks, children };
	}

	const before = old?.kind === "host" ? old : null;
	const id = before ? before.id : runtime.nextId++;
	if (!before) pass.ops.push(["create", id, node.type]);
	diffProps(pass, id, before?.props ?? {}, node.props);
	const children = reconcileList(pass, before?.children ?? [], toList(node.props.children));
	placeChildren(pass, id, before?.children.flatMap(hostIds) ?? [], children.flatMap(hostIds));
	return { kind: "host", id, type: node.type, key: node.key, props: { ...node.props }, children };
}

/** 子の指定を配列にする。 */
function toList(children: Child): Child[] {
	return Array.isArray(children) ? children : [children];
}

/** 子を key で対応付ける。key がなければ位置で対応付ける。 */
function reconcileList(pass: Pass, previous: Instance[], next: Child[]): Instance[] {
	/** key があれば key、なければ位置で枠の名前を作る。 */
	const slot = (key: unknown, index: number) =>
		key === null || key === undefined ? `#${index}` : `k${typeof key}:${key}`;
	const old = new Map<string, Instance>();
	previous.forEach((instance, i) =>
		old.set(slot("key" in instance ? instance.key : null, i), instance),
	);

	const keys = new Set<string>();
	// 同じ兄弟に同じ key が二度あると、次の描画で古い要素の所有者を見失う。
	const result = next.map((child, i) => {
		const node = toVNode(child);
		const name = slot(node && typeof node !== "string" ? node.key : null, i);
		if (name.startsWith("k")) {
			if (keys.has(name)) throw new Error("Velix: 同じ親の中で key が重複しています");
			keys.add(name);
		}
		const match = old.get(name);
		if (match && sameKind(match, node)) {
			old.delete(name);
			return reconcile(pass, match, child);
		}
		return reconcile(pass, null, child);
	});

	for (const gone of old.values()) {
		for (const id of hostIds(gone)) pass.ops.push(["remove", id]);
		collectCleanups(pass, gone);
	}
	return result;
}

/** インスタンスが親に加える Engine のノード。 */
export function hostIds(instance: Instance): number[] {
	if (instance.kind === "empty") return [];
	if (instance.kind === "group") return instance.children.flatMap(hostIds);
	return [instance.id];
}

/**
 * 旧位置の最長増加部分列を求め、その順序を維持できる要素を返す。
 * 兄弟ごとに配列を繰り返し検索せず、O(n log n) で移動対象を決める。
 */
function stationary(previous: number[], next: number[]): Set<number> {
	const position = new Map<number, number>();
	previous.forEach((id, index) => position.set(id, index));
	const tails: number[] = [];
	const indices: number[] = [];
	const parent = new Int32Array(next.length);
	for (let i = 0; i < next.length; i++) {
		const old = position.get(next[i]!);
		if (old === undefined) continue;
		let low = 0;
		let high = tails.length;
		while (low < high) {
			const mid = (low + high) >>> 1;
			if (tails[mid]! < old) low = mid + 1;
			else high = mid;
		}
		tails[low] = old;
		parent[i] = low === 0 ? -1 : indices[low - 1]!;
		indices[low] = i;
	}
	const keep = new Set<number>();
	for (let i = indices.at(-1) ?? -1; i >= 0; i = parent[i]!) keep.add(next[i]!);
	return keep;
}

/** 末尾への追加は順番に行う。移動時は挿入先が先に確定するよう後ろから並べる。 */
function placeChildren(pass: Pass, parent: number, previous: number[], next: number[]): void {
	if (next.length === 0) return;
	if (previous.length <= next.length && previous.every((id, i) => next[i] === id)) {
		for (let i = previous.length; i < next.length; i++) {
			pass.ops.push(["insert", parent, next[i], null]);
		}
		return;
	}
	const keep = stationary(previous, next);
	for (let i = next.length - 1; i >= 0; i--) {
		if (!keep.has(next[i]!)) {
			pass.ops.push(["insert", parent, next[i], next[i + 1] ?? null]);
		}
	}
}

/** 外れる部分の effect の後始末を集める。 */
function collectCleanups(pass: Pass, instance: Instance): void {
	if (instance.kind === "empty" || instance.kind === "text") return;
	instance.children.forEach((child) => collectCleanups(pass, child));
	if (instance.kind !== "group") return;
	for (const hook of instance.hooks.values()) {
		if (hook.kind === "effect" && hook.cleanup) pass.cleanups.push(hook.cleanup);
		if (hook.kind === "state") {
			const cancel = motionCleanup(hook);
			if (cancel) pass.cleanups.push(cancel);
		}
	}
}

setFlush(flush);
