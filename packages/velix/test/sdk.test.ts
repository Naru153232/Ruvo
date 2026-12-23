// SDK の描画、イベント、状態保持を代役のホストで検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
(globalThis as any).__velix.viewport = { width: 100, height: 200, scale: 2 };
const {
	render,
	useState,
	useEffect,
	useViewport,
	onAppEvent,
	state,
	View,
	Text,
	Button,
	__velixStart,
} = await import("velix");
const { jsx, jsxs, Fragment } = await import("velix/jsx-runtime");

/** text 要素を作る。 */
const text = (children: unknown, key?: string) => jsx("text", { children }, key);

test("renders elements, text and props in one commit", () => {
	host.batches.length = 0;
	render(
		jsxs("view", {
			class: "a",
			style: { flexGrow: 1, marginTop: 4, backgroundColor: "red" },
			children: [text(["n=", 1]), false, jsx("input", { value: "v", disabled: false })],
		}),
	);
	assert.equal(host.batches.length, 1);
	assert.equal(
		host.dump(),
		'<view class=a style=flex-grow: 1; margin-top: 4px; background-color: red><text>"n=""1"</text><input value=v disabled=false></input></view>',
	);
});

test("events update state and bubble to the nearest handler", () => {
	const seen: unknown[] = [];

	/** 押すと増えるテスト用の部品。 */
	function Counter() {
		const [n, setN] = useState(0);

		return jsx("view", {
			onPointerUp: (e: { pointerId: number; type: string }) =>
				seen.push([e.type, e.pointerId]),
			children: jsx("button", {
				onClick: () => {
					setN((v) => v + 1);
					setN((v) => v + 1);
				},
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

	render(
		jsx("view", {
			onClick: () => outer++,
			children: jsx("button", {
				onClick: (e: { stopPropagation(): void }) => e.stopPropagation(),
			}),
		}),
	);
	host.emit(host.find((n) => n.tag === "button").id, "click");
	assert.equal(outer, 0);
});

test("keyed children are moved, added and removed without being recreated", () => {
	let set!: (v: string[]) => void;

	/** 並べ替えを試す部品。 */
	function List() {
		const [items, setItems] = useState(["a", "b", "c"]);

		set = setItems;
		return jsxs("view", { children: [items.map((i) => text(i, i)), text("end")] });
	}
	render(jsx(List, {}));
	/** 表示中の文字を持つ要素の id。 */
	const idOf = (label: string) =>
		host.find((n) => n.tag === "#text" && n.text === label).parent!.id;
	const before = { a: idOf("a"), c: idOf("c"), end: idOf("end") };

	set(["c", "d", "a"]);
	assert.equal(
		host.dump(),
		'<view><text>"c"</text><text>"d"</text><text>"a"</text><text>"end"</text></view>',
	);
	assert.deepEqual({ a: idOf("a"), c: idOf("c"), end: idOf("end") }, before);
});

test("conditional children keep their siblings' state, and effects are cleaned up", () => {
	const log: string[] = [];
	let toggle!: () => void;
	let bump!: () => void;

	/** 出し入れされる部品。 */
	function Extra() {
		useEffect(() => {
			log.push("on");
			return () => log.push("off");
		}, []);
		return text("extra");
	}
	/** 状態が残るべき部品。 */
	function Kept() {
		const [n, setN] = useState(0);

		bump = () => setN(n + 1);
		return text(n);
	}
	/** テスト用の画面。 */
	function App() {
		const [show, setShow] = useState(true);

		toggle = () => setShow(!show);
		return jsx(Fragment, {
			children: jsxs("view", { children: [show && jsx(Extra, {}), jsx(Kept, {})] }),
		});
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

test("rendering something else removes the previous tree", () => {
	render(text("one"));
	const old = host.root!.id;

	render(jsx("view", {}));
	assert.equal(host.dump(), "<view></view>");
	assert.ok(host.batches.at(-1)!.some((op) => op[0] === "remove" && op[1] === old));
});

test("a render that throws leaves the screen as it was", () => {
	render(text("good"));
	host.batches.length = 0;
	/** 必ず失敗する部品。 */
	function Broken(): never {
		throw new Error("boom");
	}
	assert.throws(() => render(jsx(Broken, {})), /boom/);
	assert.equal(host.dump(), '<text>"good"</text>');
	assert.deepEqual(host.batches, []);
});

test("the root must be a single element", () => {
	assert.throws(
		() => render(jsxs(Fragment, { children: [text("a"), text("b")] })),
		/single element/,
	);
});

test("viewport, safe area, pause and resume reach the app", () => {
	const states: string[] = [];
	const offPause = onAppEvent("pause", () => states.push("pause"));

	onAppEvent("resume", () => states.push("resume"));
	/** テスト用の画面。 */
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

	/** 最初の root になる部品。 */
	function First() {
		useEffect(() => () => void log.push("cleaned"), []);
		return text("first");
	}
	/** テスト用の画面。 */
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
	render(
		jsx("view", {
			tabIndex: 2,
			onLongPress: () => seen.push("longpress"),
			onKeyDown: (e: { key: string }) => seen.push(e.key),
		} as any),
	);
	assert.ok(
		host.batches[0]!.some((op) => op[0] === "prop" && op[2] === "tabIndex" && op[3] === 2),
	);
	host.emit(host.root!.id, "longpress", { x: 0, y: 0 });
	host.emit(host.root!.id, "keydown", { key: "a" });
	assert.deepEqual(seen, ["longpress", "a"]);
});

/** compiler がコンポーネントに付ける印を再現する。 */
const tagged = <T extends object>(id: string, fn: T): T => Object.assign(fn, { $$velix: id });

test("the View / Text / Button / state style of writing works", () => {
	const count = state(0, "a.tsx#count");

	/** テスト用の画面。 */
	function App() {
		return jsxs(View, {
			className: "app",
			children: [
				jsx(Text, { children: count.value }),
				jsx(Button, { onPress: () => count.value++, children: "+" }),
			],
		});
	}
	__velixStart(App, "a.tsx");
	host.emit(host.find((n) => n.tag === "button").id, "click", { x: 0, y: 0 });
	assert.equal(host.dump(), '<view class=app><text>"1"</text><button>"+"</button></view>');
});

test("reloading keeps module and component state, and the nodes on screen", () => {
	const log: string[] = [];

	/** モジュールの(再)評価を再現する。 */
	function load(label: string, extra: boolean) {
		const total = state(0, "b.tsx#total");
		const Counter = tagged("b.tsx#Counter", () => {
			if (extra) {
				state("new", "added");
			}

			const n = state(0, "n");
			const [m, setM] = useState(0, "m");

			useEffect(() => {
				log.push(`on ${label}`);
				return () => log.push(`off ${label}`);
			}, []);
			return jsx(Button, {
				onPress: () => {
					n.value++;
					setM(m + 2);
					total.value += 3;
				},
				children: `${label} ${n.value} ${m} ${total.value}`,
			});
		});

		__velixStart(
			tagged("b.tsx#App", () => jsx(View, { children: jsx(Counter, {}) })),
			"b.tsx",
		);
	}
	load("v1", false);
	const button = host.find((n) => n.tag === "button");

	host.emit(button.id, "click");
	load("v2", true);
	assert.equal(host.dump(), '<view><button>"v2 1 2 3"</button></view>');
	assert.equal(host.find((n) => n.tag === "button").id, button.id);
	assert.deepEqual(log, ["on v1", "off v1", "on v2"]);
});

test("state whose kind of initial value changed starts over", () => {
	/** モジュールの(再)評価を再現する。 */
	const load = (initial: unknown) => {
		const shared = state(initial, "c.tsx#shared");
		const App = tagged("c.tsx#App", () => {
			const local = state(initial, "local");

			return jsx(Button, {
				onPress: () => {
					shared.value = 5;
					local.value = 5;
				},
				children: `${shared.value},${local.value}`,
			});
		});

		__velixStart(App, "c.tsx");
	};

	load(0);
	host.emit(host.root!.id, "click");
	load("text");
	assert.equal(host.dump(), '<button>"text,text"</button>');
});

test("a reload that throws keeps the screen and the state", () => {
	/** モジュールの(再)評価を再現する。 */
	const load = (broken: boolean) => {
		const App = tagged("d.tsx#App", () => {
			const n = state(0, "n");

			if (broken) {
				throw new Error("boom");
			}

			return jsx(Button, { onPress: () => n.value++, children: n.value });
		});

		__velixStart(App, "d.tsx");
	};

	load(false);
	host.emit(host.root!.id, "click");
	assert.throws(() => load(true), /boom/);
	host.emit(host.root!.id, "click");
	assert.equal(host.dump(), '<button>"2"</button>');
	load(false);
	assert.equal(host.dump(), '<button>"2"</button>');
});

test("SDK を評価し直すと、イベントの受け口も新しくなる", async () => {
	let registered = 0;
	const engine = (globalThis as any).__velix;
	const original = engine.onEvent;

	engine.onEvent = (handler: never) => {
		registered++;
		original(handler);
	};
	// クエリを付けると、同じファイルが別のモジュールとしてもう一度評価される。
	const { getViewport } = await import("velix");

	host.emit(0, "viewport", { width: 390, height: 844 });
	await import("../src/app.ts" + "?again");
	engine.onEvent = original;
	assert.equal(registered, 1);
	// 起動時の viewport で、届いた後の値を上書きしない。
	assert.equal(getViewport().width, 390);
});

test("state() に渡した関数は、呼ばずに値として持つ", () => {
	const double = state((n: number) => n * 2);

	assert.equal(double.value(2), 4);
});

test("preventDefault() したイベントは、処理済みを Engine に返す", () => {
	render(
		jsx(View, {
			onKeyDown: (e: { key: string; preventDefault(): void }) => {
				if (e.key === "GoBack") {
					e.preventDefault();
				}
			},
		}),
	);
	const id = host.root!.id;

	assert.equal(host.emit(id, "keydown", { key: "GoBack" }), true);
	assert.equal(host.emit(id, "keydown", { key: "a" }), undefined);
	// 画面に紐づかない形で届いても同じ。
	const stop = onAppEvent("keydown", (e) => e.preventDefault());

	assert.equal(host.emit(0, "keydown", { key: "GoBack" }), true);
	stop();
	assert.equal(host.emit(0, "keydown", { key: "GoBack" }), undefined);
});
