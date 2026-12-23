// Sent to the engine as the module `velix`. It may only import
// `velix/jsx-runtime` at run time, and must not depend on a particular JS
// engine, the DOM or Node: it runs in JavaScriptCore, browsers and embedded
// engines alike.
import { Fragment, jsx } from "velix/jsx-runtime";
import type { Child, Component, ElementProps, VNode } from "velix/jsx-runtime";

export { Fragment } from "velix/jsx-runtime";

/** Elements the engine draws, usable as components. */
export const View = "view" as unknown as Component<ElementProps["view"]>;
export const Text = "text" as unknown as Component<ElementProps["text"]>;
export const Button = "button" as unknown as Component<ElementProps["button"]>;
export const Input = "input" as unknown as Component<ElementProps["input"]>;
export const Image = "image" as unknown as Component<ElementProps["image"]>;
export type {
  Child, ClickEvent, Component, FocusEvent, InputEvent, Key, KeyEvent, PointerEvent, ScrollEvent, Style, VNode,
} from "velix/jsx-runtime";

/** The object the engine puts on `globalThis`. */
type Engine = {
  commit(ops: unknown[][]): void;
  onEvent(handler: (id: number, type: string, payload: any) => void): void;
  /** The viewport at startup; later changes arrive as `viewport` events. */
  viewport?: Partial<Viewport>;
};

type PropValue = string | number | boolean | null;

export type Insets = { top: number; right: number; bottom: number; left: number };

export type Viewport = {
  width: number;
  height: number;
  scale: number;
  orientation: "portrait" | "landscape";
  safeArea: Insets;
  /** Height covered by the software keyboard. */
  keyboardHeight: number;
};

export type AppEvent = "pause" | "resume" | "viewport" | "memorywarning";

type Cleanup = void | (() => void);

/** A value that redraws the app when it is assigned. */
export type State<T> = { value: T };

type StateCell = State<unknown> & {
  kind: "state";
  /** Kind of the initial value; a reload that changes it starts over. */
  initial: string;
  set: (next: unknown) => void;
};
type EffectCell = { kind: "effect"; ran: boolean; deps: unknown[] | undefined; cleanup: Cleanup };
type Hooks = Map<string, StateCell | EffectCell>;

type Instance =
  | { kind: "empty" }
  | { kind: "text"; id: number; text: string }
  | { kind: "host"; id: number; type: string; key: unknown; props: Record<string, any>; children: Instance[] }
  | { kind: "group"; type: unknown; key: unknown; hooks: Hooks; children: Instance[] };

type Runtime = {
  nextId: number;
  element: Child;
  tree: Instance | null;
  dirty: boolean;
  busy: boolean;
  listeners: Map<string, Set<(payload: any) => void>>;
  viewport: Viewport;
  /** State declared outside components, by the key the compiler gave it. */
  states: Map<string, StateCell>;
  engine: Engine | null;
};

const NO_INSETS: Insets = { top: 0, right: 0, bottom: 0, left: 0 };

// Kept on globalThis so that reloading this module does not reuse node ids or
// forget what is on screen.
const runtime: Runtime = ((globalThis as any).__velixRuntime ??= {
  nextId: 1,
  element: null,
  tree: null,
  dirty: false,
  busy: false,
  listeners: new Map(),
  viewport: { width: 0, height: 0, scale: 1, orientation: "portrait", safeArea: NO_INSETS, keyboardHeight: 0 },
  engine: null,
  states: new Map(),
});

function connect(): Engine {
  const engine = (globalThis as any).__velix as Engine | undefined;
  if (!engine) throw new Error("velix: globalThis.__velix is missing; run the app in the Velix engine");
  if (runtime.engine !== engine) {
    runtime.engine = engine;
    updateViewport(engine.viewport);
    engine.onEvent(dispatch);
  }
  return engine;
}

function updateViewport(change: Partial<Viewport> | undefined): void {
  if (!change) return;
  const safeArea = { ...runtime.viewport.safeArea, ...change.safeArea };
  runtime.viewport = { ...runtime.viewport, ...change, safeArea };
}

// Subscribe as early as possible so that no viewport event is missed.
if ((globalThis as any).__velix) connect();

// ---- state and hooks -------------------------------------------------------
//
// The `key` arguments are added by the compiler from the name of the variable,
// so that state survives when a file is edited and its module runs again.

/** The component being rendered. */
let current: {
  previous: Hooks;
  next: Hooks;
  index: number;
  reloaded: boolean;
  effects: Array<() => void>;
} | null = null;

const typeName = (value: unknown) => (value === null ? "null" : typeof value);

function createState(initial: unknown): StateCell {
  let value = typeof initial === "function" ? (initial as () => unknown)() : initial;
  const cell: StateCell = {
    kind: "state",
    initial: typeName(initial),
    get value() {
      return value;
    },
    set value(next) {
      if (Object.is(next, value)) return;
      value = next;
      schedule();
    },
    set: (next) => {
      cell.value = typeof next === "function" ? (next as (previous: unknown) => unknown)(value) : next;
    },
  };
  return cell;
}

/** The state cell of the component being rendered, kept between renders. */
function componentState(initial: unknown, key: string | undefined): StateCell {
  const { previous, next, reloaded } = current!;
  const name = key ?? `#${current!.index++}`;
  const found = previous.get(name);
  const kept = found?.kind === "state" && (!reloaded || found.initial === typeName(initial));
  const cell = kept ? (found as StateCell) : createState(initial);
  next.set(name, cell);
  return cell;
}

/**
 * State that can be declared in a component or at the top of a file. Read and
 * assign `.value`; changing the inside of an object does not redraw.
 */
export function state<T>(initial: T, key?: string): State<T> {
  if (current) return componentState(initial, key) as State<T>;
  const found = key === undefined ? undefined : runtime.states.get(key);
  if (found && found.initial === typeName(initial)) return found as State<T>;
  const cell = createState(initial);
  if (key !== undefined) runtime.states.set(key, cell);
  return cell as State<T>;
}

export function useState<T>(initial: T | (() => T), key?: string): [T, (next: T | ((previous: T) => T)) => void] {
  if (!current) throw new Error("velix: hooks can only be called while a component renders");
  const cell = componentState(initial, key);
  return [cell.value as T, cell.set as (next: T | ((previous: T) => T)) => void];
}

export function useEffect(effect: () => Cleanup, deps?: unknown[]): void {
  if (!current) throw new Error("velix: hooks can only be called while a component renders");
  const name = `#${current.index++}`;
  const found = current.reloaded ? undefined : current.previous.get(name);
  const cell: EffectCell =
    found?.kind === "effect" ? found : { kind: "effect", ran: false, deps: undefined, cleanup: undefined };
  current.next.set(name, cell);
  const unchanged =
    cell.ran && deps && cell.deps && deps.length === cell.deps.length && deps.every((d, i) => Object.is(d, cell.deps![i]));
  if (unchanged) return;
  current.effects.push(() => {
    cell.cleanup?.();
    cell.ran = true;
    cell.deps = deps;
    cell.cleanup = effect();
  });
}

// ---- app events -----------------------------------------------------------

/** Listens to an app-wide event. Returns a function that stops listening. */
export function onAppEvent(type: AppEvent, listener: (payload: any) => void): () => void {
  let set = runtime.listeners.get(type);
  if (!set) runtime.listeners.set(type, (set = new Set()));
  set.add(listener);
  return () => void set.delete(listener);
}

export function getViewport(): Viewport {
  return runtime.viewport;
}

/** The viewport, re-rendering the component when it changes. */
export function useViewport(): Viewport {
  const [viewport, setViewport] = useState(runtime.viewport);
  useEffect(() => {
    setViewport(runtime.viewport);
    return onAppEvent("viewport", () => setViewport(runtime.viewport));
  }, []);
  return viewport;
}

// ---- rendering ------------------------------------------------------------

/**
 * Puts `element` on screen. What is already there is reused where the types
 * match, which is how state survives a reload.
 */
export function render(element: Child): void {
  connect();
  const previous = { element: runtime.element, tree: runtime.tree };
  runtime.element = element;
  try {
    batch(flush);
  } catch (error) {
    if (runtime.tree === previous.tree) runtime.element = previous.element;
    throw error;
  }
}

/** Shows the default export of the entry module. Added by the compiler. */
export function __velixStart(app: unknown, entry: string): void {
  if (typeof app !== "function") return;
  (app as { $$velix?: string }).$$velix ??= `${entry}#default`;
  render(jsx(app as Component, {}));
}

function schedule(): void {
  // Nothing is on screen yet while the modules are first being evaluated.
  if (!runtime.tree) return;
  runtime.dirty = true;
  if (!runtime.busy) batch(() => {});
}

/** Runs `work`, then renders once for all the state changes it made. */
function batch(work: () => void): void {
  const nested = runtime.busy;
  runtime.busy = true;
  try {
    work();
  } finally {
    if (!nested) {
      try {
        for (let round = 0; runtime.dirty; round++) {
          if (round === 50) {
            runtime.dirty = false;
            throw new Error("velix: too many re-renders; is state set during every render?");
          }
          flush();
        }
      } finally {
        runtime.busy = false;
      }
    }
  }
}

type Pass = { ops: unknown[][]; effects: Array<() => void>; cleanups: Array<() => void> };

/**
 * Renders the whole tree and commits the difference. Nothing is changed if a
 * component throws.
 */
function flush(): void {
  runtime.dirty = false;
  const pass: Pass = { ops: [], effects: [], cleanups: [] };
  const old = runtime.tree;
  const tree = reconcile(pass, old, runtime.element);
  const roots = hostIds(tree);
  if (roots.length !== 1) throw new Error("velix: render() needs a single element at the root");
  if (!old || hostIds(old)[0] !== roots[0]) {
    pass.ops.push(["root", roots[0]]);
    const stale = old && hostIds(old)[0];
    // A component that swapped its own root has already removed the old one.
    if (stale && !pass.ops.some((op) => op[0] === "remove" && op[1] === stale)) pass.ops.push(["remove", stale]);
  }
  if (old && !sameKind(old, toVNode(runtime.element))) collectCleanups(pass, old);
  runtime.tree = tree;
  if (pass.ops.length) connect().commit(pass.ops);
  pass.cleanups.forEach((run) => run());
  pass.effects.forEach((run) => run());
}

function toVNode(child: Child): VNode | string | null {
  if (child === null || child === undefined || typeof child === "boolean") return null;
  if (typeof child === "string" || typeof child === "number") return String(child);
  // An array keeps its own slot, so its length does not shift its siblings.
  if (Array.isArray(child)) return { type: Fragment, props: { children: child }, key: null };
  return child;
}

/** A component keeps its identity when its module is evaluated again. */
const identity = (type: unknown) => (typeof type === "function" && (type as { $$velix?: string }).$$velix) || type;

function sameKind(previous: Instance, node: VNode | string | null): boolean {
  if (node === null) return previous.kind === "empty";
  if (typeof node === "string") return previous.kind === "text";
  return (previous.kind === "host" || previous.kind === "group") && identity(previous.type) === identity(node.type) && previous.key === node.key;
}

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
      // A new function with the same identity means its file was edited.
      const reloaded = before !== null && before.type !== node.type;
      const outer = current;
      current = { previous: before?.hooks ?? new Map(), next: hooks, index: 0, reloaded, effects: pass.effects };
      try {
        rendered = [(node.type as (props: any) => Child)(node.props)];
      } finally {
        current = outer;
      }
      // Effects the component no longer has, or had before the edit.
      for (const [name, hook] of before?.hooks ?? []) {
        if (hook.kind === "effect" && hook.cleanup && hooks.get(name) !== hook) pass.cleanups.push(hook.cleanup);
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

function toList(children: Child): Child[] {
  return Array.isArray(children) ? children : [children];
}

/** Matches children by key, or by position when they have none. */
function reconcileList(pass: Pass, previous: Instance[], next: Child[]): Instance[] {
  const slot = (key: unknown, index: number) => (key === null || key === undefined ? `#${index}` : `k${key}`);
  const old = new Map<string, Instance>();
  previous.forEach((instance, i) => old.set(slot("key" in instance ? instance.key : null, i), instance));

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

/** The engine nodes an instance contributes to its parent. */
function hostIds(instance: Instance): number[] {
  if (instance.kind === "empty") return [];
  if (instance.kind === "group") return instance.children.flatMap(hostIds);
  return [instance.id];
}

/** Emits the fewest simple inserts that turn `previous` into `next`. */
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

function collectCleanups(pass: Pass, instance: Instance): void {
  if (instance.kind === "empty" || instance.kind === "text") return;
  instance.children.forEach((child) => collectCleanups(pass, child));
  if (instance.kind !== "group") return;
  for (const hook of instance.hooks.values()) {
    if (hook.kind === "effect" && hook.cleanup) pass.cleanups.push(hook.cleanup);
  }
}

// ---- props ----------------------------------------------------------------

const UNITLESS = new Set(["flex", "flexGrow", "flexShrink", "fontWeight", "lineHeight", "opacity", "order", "zIndex"]);

function propValue(name: string, value: unknown): PropValue {
  if (value === null || value === undefined) return null;
  if (typeof value === "boolean" || typeof value === "number") return name === "style" || name === "class" ? null : value;
  if (name === "style" && typeof value === "object") {
    return Object.entries(value as Record<string, unknown>)
      .filter(([, v]) => v !== null && v !== undefined)
      .map(([k, v]) => {
        const css = k.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
        return `${css}: ${typeof v === "number" && v !== 0 && !UNITLESS.has(k) ? `${v}px` : v}`;
      })
      .join("; ");
  }
  return String(value);
}

const isProp = (name: string) =>
  name !== "children" && name !== "key" && name !== "className" && !/^on[A-Z]/.test(name);

/** `className` is another spelling of `class`. */
function withClass(props: Record<string, any>): Record<string, any> {
  return "className" in props ? { ...props, class: props.className ?? props.class } : props;
}

function diffProps(pass: Pass, id: number, previous: Record<string, any>, next: Record<string, any>): void {
  const before = withClass(previous);
  const after = withClass(next);
  for (const name of new Set([...Object.keys(before), ...Object.keys(after)])) {
    if (!isProp(name)) continue;
    const value = propValue(name, after[name]);
    if (value !== propValue(name, before[name])) pass.ops.push(["prop", id, name, value]);
  }
}

// ---- events ---------------------------------------------------------------

type HostInstance = Extract<Instance, { kind: "host" }>;

/** Host elements from the node `id` up to the root. */
function pathTo(id: number, instance: Instance): HostInstance[] | null {
  if (instance.kind === "empty") return null;
  if (instance.kind === "text") return instance.id === id ? [] : null;
  if (instance.kind === "host" && instance.id === id) return [instance];
  for (const child of instance.children) {
    const path = pathTo(id, child);
    if (path) return instance.kind === "host" ? [...path, instance] : path;
  }
  return null;
}

function dispatch(id: number, type: string, payload: any): void {
  batch(() => {
    if (id === 0) {
      if (type === "viewport") updateViewport(payload);
      for (const listener of [...(runtime.listeners.get(type) ?? [])]) listener(payload);
      return;
    }
    const path = runtime.tree && pathTo(id, runtime.tree);
    if (!path) return;
    // Remember what the engine shows, so a controlled input can be restored.
    if (type === "input" && path[0]?.id === id && "value" in path[0].props) path[0].props.value = payload?.value;
    let stopped = false;
    const event = { ...payload, type, stopPropagation: () => void (stopped = true) };
    // `onPress` is the cross-platform name for a click or tap.
    const wanted = type === "click" ? ["onpress", "onclick"] : [`on${type}`];
    for (const element of path) {
      const names = Object.keys(element.props);
      const name = wanted.map((w) => names.find((key) => key.toLowerCase() === w)).find(Boolean);
      if (name) element.props[name]?.(event);
      if (stopped) break;
    }
    // A controlled input must be compared again even if no state changed.
    if (type === "input") runtime.dirty = true;
  });
}
