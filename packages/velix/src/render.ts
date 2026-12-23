// 仮想ツリーを前回と比べ、差分を commit の ops にする。
import { Fragment } from "velix/jsx-runtime";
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
		key === null || key === undefined ? `#${index}` : `k${key}`;
	const old = new Map<string, Instance>();
	previous.forEach((instance, i) =>
		old.set(slot("key" in instance ? instance.key : null, i), instance),
	);

	const result = next.map((child, i) => {
		const node = toVNode(child);
		const name = slot(node && typeof node !== "string" ? node.key : null, i);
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

/** `previous` を `next` にする insert を出す。 */
function placeChildren(pass: Pass, parent: number, previous: number[], next: number[]): void {
	const wanted = new Set(next);
	const order = previous.filter((id) => wanted.has(id));
	let before: number | null = null;
	for (let i = next.length - 1; i >= 0; i--) {
		const id = next[i]!;
		const at = order.indexOf(id);
		const follows = at < 0 ? null : (order[at + 1] ?? null);
		if (at < 0 || follows !== before) {
			if (at >= 0) order.splice(at, 1);
			order.splice(before === null ? order.length : order.indexOf(before), 0, id);
			pass.ops.push(["insert", parent, id, before]);
		}
		before = id;
	}
}

/** 外れる部分の effect の後始末を集める。 */
function collectCleanups(pass: Pass, instance: Instance): void {
	if (instance.kind === "empty" || instance.kind === "text") return;
	instance.children.forEach((child) => collectCleanups(pass, child));
	if (instance.kind !== "group") return;
	for (const hook of instance.hooks.values()) {
		if (hook.kind === "effect" && hook.cleanup) pass.cleanups.push(hook.cleanup);
	}
}

setFlush(flush);
