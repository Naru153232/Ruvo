// 変わった状態に依存する部分だけを再評価することと、その際に守る境界を検証する。
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import type { Child, VNode } from "velix";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const {
	batch,
	Button,
	computed,
	effect,
	Fragment,
	Input,
	render,
	state,
	Text,
	useEffect,
	useState,
	View,
} = await import("velix");
const { jsx } = await import("velix/jsx-runtime");
const { Router, router, Screen } = await import("velix/router");

/** コンポーネントごとの再評価の回数。 */
const runs = new Map<string, number>();
beforeEach(() => runs.clear());

/** 再評価を名前ごとに数える。 */
function count(name: string): void {
	runs.set(name, (runs.get(name) ?? 0) + 1);
}

/** 前回の確認以降の回数を取り出す。 */
function taken(): Record<string, number> {
	const result = Object.fromEntries(runs);

	runs.clear();
	return result;
}

test("状態を読んだコンポーネントだけを再評価し、祖先と兄弟は評価しない", () => {
	const n = state(0);

	/** 状態を読む部品。 */
	function Reader(): VNode {
		count("Reader");
		return jsx(Text, { children: n.value });
	}
	/** 状態を読まない部品。 */
	function Other(): VNode {
		count("Other");
		return jsx(Text, { children: "固定" });
	}
	/** 二つの部品を並べる。 */
	function App(): VNode {
		count("App");
		return jsx(View, { children: [jsx(Other, {}), jsx(View, { children: jsx(Reader, {}) })] });
	}
	render(jsx(App, {}));
	assert.deepEqual(taken(), { App: 1, Other: 1, Reader: 1 });
	host.batches.length = 0;
	n.value = 1;
	assert.deepEqual(taken(), { Reader: 1 });
	assert.deepEqual(host.batches.map((ops) => ops.map(([op]) => op)), [["setText"]]);
	assert.match(host.dump(), /"固定".*"1"/);
});

test("親が再評価されても、同じ文字や数だけを受け取る子は評価しない", () => {
	const n = state(0);

	/** 名前と値を表示する。 */
	function Label({ name, value }: { name: string; value: number }): VNode {
		count(name);
		return jsx(Text, { children: `${name}${value}` });
	}
	/** 片方の子にだけ変わる値を渡す。 */
	function App(): VNode {
		count("App");
		return jsx(View, { children: [
			jsx(Label, { name: "固定", value: 0 }),
			jsx(Label, { name: "変化", value: n.value }),
		] });
	}
	render(jsx(App, {}));
	taken();
	n.value = 1;
	assert.deepEqual(taken(), { App: 1, 変化: 1 });
	assert.match(host.dump(), /"固定0".*"変化1"/);
});

test("配列や関数を受け取る子は、中身の変化を判断できないため評価する", () => {
	const n = state(0);
	const items: string[] = [];

	/** 件数を表示する。 */
	function List({ values }: { values: string[] }): VNode {
		return jsx(Text, { children: `${values.length} 件` });
	}
	/** 同じ配列を渡し続ける。 */
	function App(): VNode {
		return jsx(View, { children: [jsx(Text, { children: n.value }), jsx(List, { values: items })] });
	}
	render(jsx(App, {}));
	items.push("月");
	n.value++;
	assert.match(host.dump(), /"1 件"/);
});

test("評価を省いた親の下でも、子孫の状態の変化を同時に反映する", () => {
	const top = state("a");
	const deep = state("b");

	/** 深い位置で状態を読む。 */
	function Leaf(): VNode {
		count("Leaf");
		return jsx(Text, { children: deep.value });
	}
	/** 状態を読まない中間の部品。 */
	function Middle(): VNode {
		count("Middle");
		return jsx(View, { children: jsx(Leaf, {}) });
	}
	/** 自身も別の状態を読む。 */
	function App(): VNode {
		count("App");
		return jsx(View, { children: [jsx(Text, { children: top.value }), jsx(Middle, {})] });
	}
	render(jsx(App, {}));
	taken();
	host.emit(0, "resume");
	assert.deepEqual(taken(), {});
	const press = effect(() => { deep.value = top.value + "!"; });

	taken();
	top.value = "c";
	assert.deepEqual(taken(), { App: 1, Leaf: 1 });
	assert.match(host.dump(), /"c".*"c!"/);
	press();
});

test("子として渡された要素は、受け取った側だけが変わっても評価しない", () => {
	let toggle!: () => void;

	/** 開閉の状態だけを持つ。 */
	function Panel({ children }: { children: Child }): VNode {
		count("Panel");
		const [open, setOpen] = useState(false);

		toggle = () => setOpen(!open);
		return jsx(View, { className: open ? "open" : "closed", children });
	}
	/** 渡される側の内容。 */
	function Content(): VNode {
		count("Content");
		return jsx(Text, { children: "内容" });
	}
	render(jsx(Panel, { children: jsx(Content, {}) }));
	taken();
	toggle();
	assert.deepEqual(taken(), { Panel: 1 });
	assert.match(host.dump(), /class=open/);
});

test("部品だけの更新でも、増減した要素を兄弟の間の正しい位置に置く", () => {
	const names = state(["b"]);

	/** 要素の数が変わり、空にもなる部品。 */
	function Rows(): VNode {
		return jsx(Fragment, { children: names.value.map((name) => jsx(Text, { children: name }, name)) });
	}
	/** 前後に固定の要素を置く。 */
	function App(): VNode {
		count("App");
		return jsx(View, { children: [
			jsx(Text, { children: "始" }), jsx(Rows, {}), jsx(Text, { children: "終" }),
		] });
	}
	render(jsx(App, {}));
	taken();
	/** 表示順の文字。 */
	const shown = () => host.root!.children.map((node) => node.children[0]!.text).join("");

	for (const next of [["a", "b", "c"], [], ["c", "a"], ["a", "x", "c"]]) {
		names.value = next;
		assert.equal(shown(), `始${next.join("")}終`);
	}

	assert.deepEqual(taken(), {});
});

test("最上位の要素を差し替えるのが子だけでも、画面の根を移す", () => {
	const done = state(false);

	/** 種類の違う要素を返す。 */
	function Inner(): VNode {
		return done.value ? jsx(View, {}) : jsx(Text, { children: "待機" });
	}
	/** 要素を増やさずに包む。 */
	function App(): VNode {
		count("App");
		return jsx(Inner, {});
	}
	render(jsx(App, {}));
	taken();
	done.value = true;
	assert.equal(host.dump(), "<view></view>");
	assert.deepEqual(taken(), {});
});

test("分岐で読まなくなった状態と、外れた部品の状態は購読を解除する", () => {
	const first = state(true);
	const a = state("a");
	const b = state("b");
	const shown = state(true);

	/** 片方の状態だけを読む。 */
	function Choice(): VNode {
		count("Choice");
		return jsx(Text, { children: first.value ? a.value : b.value });
	}
	/** 表示と非表示を切り替える。 */
	function App(): VNode {
		return jsx(View, { children: shown.value && jsx(Choice, {}) });
	}
	render(jsx(App, {}));
	first.value = false;
	taken();
	a.value = "A";
	assert.deepEqual(taken(), {});
	b.value = "B";
	assert.deepEqual(taken(), { Choice: 1 });
	shown.value = false;
	b.value = "外";
	assert.deepEqual(taken(), {});
	assert.equal(host.dump(), "<view></view>");
});

test("計算値を読む部品は、その元の状態が変わると更新される", () => {
	const n = state(1);
	const doubled = computed(() => n.value * 2);

	/** 計算値だけを読む。 */
	function Reader(): VNode {
		count("Reader");
		return jsx(Text, { children: doubled.value });
	}
	/** 状態を読まない。 */
	function App(): VNode {
		count("App");
		return jsx(View, { children: jsx(Reader, {}) });
	}
	render(jsx(App, {}));
	taken();
	n.value = 4;
	assert.deepEqual(taken(), { Reader: 1 });
	assert.match(host.dump(), /"8"/);
});

test("属性の getter が読んだ状態も、囲んでいる部品の依存になる", () => {
	const name = state("朝");

	/** 属性だけが状態を読む。 */
	function App(): VNode {
		count("App");
		return jsx(View, { children: jsx(Text, {
			/** 差分を求めるときに読まれる。 */
			get className() { return name.value; },
			children: "空",
		}) });
	}
	render(jsx(View, { children: jsx(App, {}) }));
	name.value = "夜";
	assert.match(host.dump(), /class=夜/);
	render(jsx(Text, {
		/** 部品の外で読まれる。 */
		get children() { return name.value; },
	}));
	name.value = "昼";
	assert.equal(host.dump(), '<text>"昼"</text>');
});

test("描画中に別の部品の状態を変えても、続けて反映する", () => {
	const source = state(1);
	const copy = state(0);

	/** 先に描画される側。 */
	function Shown(): VNode {
		return jsx(Text, { children: copy.value });
	}
	/** 描画しながら値を写す。 */
	function Writer(): VNode {
		copy.value = source.value * 10;
		return jsx(Text, { children: source.value });
	}
	render(jsx(View, { children: [jsx(Shown, {}), jsx(Writer, {})] }));
	assert.match(host.dump(), /"10".*"1"/);
	source.value = 2;
	assert.match(host.dump(), /"20".*"2"/);
});

test("一つの部品が失敗したら何も変えず、直した後の更新でまとめて反映する", () => {
	const n = state(0);

	/** 正常な部品。 */
	function Good(): VNode {
		return jsx(Text, { children: `値${n.value}` });
	}
	/** 1 のときだけ失敗する部品。 */
	function Fragile(): VNode {
		if (n.value === 1) {
			throw new Error("失敗");
		}

		return jsx(Text, { children: `別${n.value}` });
	}
	render(jsx(View, { children: [jsx(Good, {}), jsx(Fragile, {})] }));
	const before = host.dump();

	assert.throws(() => { n.value = 1; }, /失敗/);
	assert.equal(host.dump(), before);
	n.value = 2;
	assert.match(host.dump(), /"値2".*"別2"/);
});

test("失敗した部品が残っていても、関係する状態が直れば取りこぼさない", () => {
	const broken = state(false);
	const other = state("a");

	/** 失敗し得る部品。 */
	function Fragile(): VNode {
		if (broken.value) {
			throw new Error("失敗");
		}

		return jsx(Text, { children: "正常" });
	}
	/** 同じ操作で変わる別の部品。 */
	function Good(): VNode {
		return jsx(Text, { children: other.value });
	}
	const both = jsx(Button, {
		onPress: () => { other.value = "b"; broken.value = true; },
		children: "変更",
	});

	render(jsx(View, { children: [both, jsx(Good, {}), jsx(Fragile, {})] }));
	assert.throws(() => host.emit(host.find((node) => node.tag === "button").id, "click"), /失敗/);
	assert.match(host.dump(), /"a"/);
	broken.value = false;
	assert.match(host.dump(), /"b".*"正常"/);
});

test("入力欄は、状態を変えない場合も状態でない値を使う場合も表示を合わせる", () => {
	let plain = "";

	/** 無関係な部品。 */
	function Other(): VNode {
		count("Other");
		return jsx(Text, { children: "固定" });
	}
	/** 値を親から受け取る入力欄。 */
	function Field({ value, onChange }: { value: string; onChange(next: string): void }): VNode {
		return jsx(Input, { value, onInput: (event: { value: string }) => onChange(event.value) });
	}
	/** 状態ではない変数を値に使い、3 文字までに制限する。 */
	function App(): VNode {
		return jsx(View, { children: [
			jsx(Other, {}),
			jsx(Field, { value: plain, onChange: (next: string) => { plain = next.slice(0, 3); } }),
		] });
	}
	render(jsx(App, {}));
	taken();
	const input = host.find((node) => node.tag === "input");

	for (const [typed, expected] of [["あい", "あい"], ["あいうえ", "あいう"], ["あいうお", "あいう"]]) {
		input.props.value = typed!;
		host.emit(input.id, "input", { value: typed });
		assert.equal(input.props.value, expected);
	}

	assert.deepEqual(taken(), {});
});

test("依存配列のない useEffect は、その部品を評価したときだけ実行する", () => {
	const mine = state(0);
	const other = state(0);
	const log: number[] = [];

	/** 評価のたびに副作用を実行する。 */
	function Watcher(): VNode {
		const value = mine.value;

		useEffect(() => { log.push(value); });
		return jsx(Text, { children: value });
	}
	/** 別の状態を読む。 */
	function Other(): VNode {
		return jsx(Text, { children: other.value });
	}
	render(jsx(View, { children: [jsx(Watcher, {}), jsx(Other, {})] }));
	other.value++;
	mine.value++;
	assert.deepEqual(log, [0, 1]);
});

test("render を呼び直したときは、すべての部品を評価する", () => {
	let label = "前";

	/** 状態ではない変数を読む。 */
	function Reader(): VNode {
		return jsx(Text, { children: label });
	}
	const screen = jsx(View, { children: jsx(Reader, {}) });

	render(screen);
	label = "後";
	render(screen);
	assert.match(host.dump(), /"後"/);
});

test("Router より先に描く部品も、表示中のパスの変化を受け取る", () => {
	/** 現在のパスを表示する。 */
	function Current(): VNode {
		return jsx(Text, { children: router.current ?? "なし" });
	}
	/** 各画面の内容。 */
	function Page(): VNode {
		return jsx(Text, { children: "画面" });
	}
	render(jsx(View, { children: [
		jsx(Current, {}),
		jsx(Router, { children: [
			jsx(Screen, { path: "/", component: Page }),
			jsx(Screen, { path: "/next", component: Page }),
		] }),
	] }));
	router.push("/next");
	assert.match(host.dump(), /"\/next"/);
	render(jsx(View, {}));
});

test("1,000 行のうち 1 行だけを変えると、再評価も 1 回だけになる", () => {
	const rows = Array.from({ length: 1000 }, (_, i) => state(i));

	/** 自分の状態だけを読む行。 */
	function Row({ index }: { index: number }): VNode {
		count("Row");
		return jsx(Text, { children: rows[index]!.value });
	}
	/** 行を並べる。 */
	function App(): VNode {
		count("App");
		return jsx(View, { children: rows.map((_, index) => jsx(Row, { index }, index)) });
	}
	render(jsx(App, {}));
	assert.deepEqual(taken(), { App: 1, Row: 1000 });
	host.batches.length = 0;
	rows[500]!.value = -1;
	assert.deepEqual(taken(), { Row: 1 });
	assert.equal(host.batches.flat().length, 1);
});

test("無作為な変更を続けても、全体を評価し直した結果と一致する", () => {
	let seed = 77;

	/** 毎回同じ順序の値を返す。 */
	function pick(limit: number): number {
		seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
		return Math.floor((seed / 4294967296) * limit);
	}
	const cells = Array.from({ length: 12 }, () => state(1));

	/** 値に応じて子の数、順序、種類が変わる部品。 */
	function Node({ at, depth }: { at: number; depth: number }): Child {
		const value = cells[at % cells.length]!.value;

		if (value === 0) {
			return null;
		}

		if (depth === 0) {
			return jsx(Text, { children: value }, value % 2);
		}

		const children = Array.from({ length: value }, (_, i) => {
			return jsx(Node, { at: at * 3 + i + 1, depth: depth - 1 }, value % 2 ? value - i : i);
		});

		return value % 3 ? jsx(Fragment, { children }) : jsx(View, { className: `v${value}`, children });
	}
	const screen = jsx(View, { children: [jsx(Node, { at: 0, depth: 4 }), jsx(Text, { children: "終" })] });

	render(screen);

	for (let round = 0; round < 400; round++) {
		batch(() => {
			for (let i = pick(4); i >= 0; i--) {
				cells[pick(cells.length)]!.value = pick(5);
			}
		});

		const partial = host.dump();

		host.batches.length = 0;
		render(screen);
		assert.deepEqual(host.batches, []);

		render(jsx(View, {}, "別"));
		render(screen);
		assert.equal(host.dump(), partial);
	}
});
