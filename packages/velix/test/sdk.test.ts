import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
(globalThis as any).__velix.viewport = { width: 100, height: 200, scale: 2 };
const { render, useState, useEffect, useViewport, onAppEvent } = await import("velix");
const { jsx, jsxs, Fragment } = await import("velix/jsx-runtime");

const text = (children: unknown, key?: string) => jsx("text", { children }, key);

test("renders elements, text and props in one commit", () => {
  host.batches.length = 0;
  render(jsxs("view", {
    class: "a",
    style: { flexGrow: 1, marginTop: 4, backgroundColor: "red" },
    children: [text(["n=", 1]), false, jsx("input", { value: "v", disabled: false })],
  }));
  assert.equal(host.batches.length, 1);
  assert.equal(
    host.dump(),
    '<view class=a style=flex-grow: 1; margin-top: 4px; background-color: red><text>"n=""1"</text><input value=v disabled=false></input></view>',
  );
});

test("events update state and bubble to the nearest handler", () => {
  const seen: unknown[] = [];
  function Counter() {
    const [n, setN] = useState(0);
    return jsx("view", {
      onPointerUp: (e: { pointerId: number; type: string }) => seen.push([e.type, e.pointerId]),
      children: jsx("button", {
        onClick: () => { setN((v) => v + 1); setN((v) => v + 1); },
        children: ["count ", n],
      }),
    });
  }
  render(jsx(Counter, {}));
  const label = host.find((n) => n.tag === "#text" && n.text === "0");
  host.batches.length = 0;
  host.emit(label.id, "click");
  assert.equal(host.dump(), '<view><button>"count ""2"</button></view>');
  assert.deepEqual(host.batches, [[["setText", label.id, "2"]]]);
  host.emit(label.id, "pointerup", { pointerId: 7 });
  assert.deepEqual(seen, [["pointerup", 7]]);
});

test("stopPropagation keeps the event from parents", () => {
  let outer = 0;
  render(jsx("view", {
    onClick: () => outer++,
    children: jsx("button", { onClick: (e: { stopPropagation(): void }) => e.stopPropagation() }),
  }));
  host.emit(host.find((n) => n.tag === "button").id, "click");
  assert.equal(outer, 0);
});

test("keyed children are moved, added and removed without being recreated", () => {
  let set!: (v: string[]) => void;
  function List() {
    const [items, setItems] = useState(["a", "b", "c"]);
    set = setItems;
    return jsxs("view", { children: [items.map((i) => text(i, i)), text("end")] });
  }
  render(jsx(List, {}));
  const idOf = (label: string) => host.find((n) => n.tag === "#text" && n.text === label).parent!.id;
  const before = { a: idOf("a"), c: idOf("c"), end: idOf("end") };
  set(["c", "d", "a"]);
  assert.equal(host.dump(), '<view><text>"c"</text><text>"d"</text><text>"a"</text><text>"end"</text></view>');
  assert.deepEqual({ a: idOf("a"), c: idOf("c"), end: idOf("end") }, before);
});

test("conditional children keep their siblings' state, and effects are cleaned up", () => {
  const log: string[] = [];
  let toggle!: () => void;
  let bump!: () => void;
  function Extra() {
    useEffect(() => { log.push("on"); return () => log.push("off"); }, []);
    return text("extra");
  }
  function Kept() {
    const [n, setN] = useState(0);
    bump = () => setN(n + 1);
    return text(n);
  }
  function App() {
    const [show, setShow] = useState(true);
    toggle = () => setShow(!show);
    return jsx(Fragment, { children: jsxs("view", { children: [show && jsx(Extra, {}), jsx(Kept, {})] }) });
  }
  render(jsx(App, {}));
  bump();
  toggle();
  assert.equal(host.dump(), '<view><text>"1"</text></view>');
  assert.deepEqual(log, ["on", "off"]);
});

test("a controlled input that rejects a change is restored", () => {
  render(jsx("input", { value: "ok", onInput: () => {} }));
  const input = host.root!;
  input.props.value = "okx"; // what the engine shows after typing
  host.batches.length = 0;
  host.emit(input.id, "input", { value: "okx" });
  assert.equal(input.props.value, "ok");
});

test("rendering again replaces the previous tree", () => {
  render(text("one"));
  const old = host.root!.id;
  render(text("two"));
  assert.equal(host.dump(), '<text>"two"</text>');
  assert.ok(host.batches.at(-1)!.some((op) => op[0] === "remove" && op[1] === old));
});

test("a render that throws leaves the screen as it was", () => {
  render(text("good"));
  host.batches.length = 0;
  function Broken(): never { throw new Error("boom"); }
  assert.throws(() => render(jsx(Broken, {})), /boom/);
  assert.equal(host.dump(), '<text>"good"</text>');
  assert.deepEqual(host.batches, []);
});

test("the root must be a single element", () => {
  assert.throws(() => render(jsxs(Fragment, { children: [text("a"), text("b")] })), /single element/);
});

test("viewport, safe area, pause and resume reach the app", () => {
  const states: string[] = [];
  const offPause = onAppEvent("pause", () => states.push("pause"));
  onAppEvent("resume", () => states.push("resume"));
  function App() {
    const v = useViewport();
    return text(`${v.width}x${v.height} top=${v.safeArea.top}`);
  }
  render(jsx(App, {}));
  assert.equal(host.dump(), '<text>"100x200 top=0"</text>');
  host.emit(0, "viewport", { width: 390, height: 844, safeArea: { top: 47 } });
  assert.equal(host.dump(), '<text>"390x844 top=47"</text>');
  host.emit(0, "pause");
  host.emit(0, "resume");
  offPause();
  host.emit(0, "pause");
  assert.deepEqual(states, ["pause", "resume"]);
});

test("replacing the root on re-render cleans up the old one", () => {
  const log: string[] = [];
  let swap!: () => void;
  function First() {
    useEffect(() => () => void log.push("cleaned"), []);
    return text("first");
  }
  function App() {
    const [done, setDone] = useState(false);
    swap = () => setDone(true);
    return done ? text("second") : jsx(First, {});
  }
  render(jsx(App, {}));
  swap();
  assert.equal(host.dump(), '<text>"second"</text>');
  assert.deepEqual(log, ["cleaned"]);
});

test("values keep their type and handler names match the engine's event names", () => {
  const seen: string[] = [];
  host.batches.length = 0;
  render(jsx("view", {
    tabIndex: 2,
    onLongPress: () => seen.push("longpress"),
    onKeyDown: (e: { key: string }) => seen.push(e.key),
  } as any));
  assert.ok(host.batches[0]!.some((op) => op[0] === "prop" && op[2] === "tabIndex" && op[3] === 2));
  host.emit(host.root!.id, "longpress", { x: 0, y: 0 });
  host.emit(host.root!.id, "keydown", { key: "a" });
  assert.deepEqual(seen, ["longpress", "a"]);
});
