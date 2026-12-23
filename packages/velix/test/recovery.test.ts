// 描画、副作用、計算値、入力の処理が例外を出した後の復旧と、後始末の継続を検証する。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { VNode } from "velix";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { batch, computed, effect, Input, render, state, Text, useEffect, View, __velixStart } =
	await import("velix");
const { jsx } = await import("velix/jsx-runtime");

test("失敗した描画だけが読んだ状態を直しても、画面が復旧する", () => {
	const shown = state(false);
	const book = state<{ title: string } | null>(null);

	/** 値がなければ例外になる。 */
	function App(): VNode {
		return jsx(Text, { children: shown.value ? book.value!.title : "一覧" });
	}
	render(jsx(View, { children: jsx(App, {}) }));

	assert.throws(() => { shown.value = true; }, TypeError);
	assert.match(host.dump(), /"一覧"/);

	book.value = { title: "海" };
	assert.match(host.dump(), /"海"/);
});

test("初めて表示する子が失敗しても、その子が読んだ状態を直すと表示される", () => {
	const shown = state(false);
	const book = state<{ title: string } | null>(null);

	/** 表示されるまで評価されない。 */
	function Detail(): VNode {
		return jsx(Text, { children: book.value!.title });
	}
	/** 状態に応じて子を加える。 */
	function App(): VNode {
		return jsx(View, { children: shown.value && jsx(View, { children: jsx(Detail, {}) }) });
	}
	render(jsx(App, {}));

	assert.throws(() => { shown.value = true; }, TypeError);
	assert.equal(host.dump(), "<view></view>");

	book.value = { title: "森" };
	assert.match(host.dump(), /"森"/);
});

test("例外を捕捉した描画と副作用も、計算値の元の状態を追跡する", () => {
	const source = state(0);
	const seen: string[] = [];
	const checked = computed(() => {
		if (source.value === 0) {
			throw new Error("未設定");
		}

		return String(source.value);
	});

	/** 計算値が使えない間は代わりの文字を返す。 */
	function read(): string {
		try {
			return checked.value;
		} catch {
			return "代わり";
		}
	}
	/** 計算値を表示する。 */
	function App(): VNode {
		return jsx(Text, { children: read() });
	}
	render(jsx(App, {}));
	const stop = effect(() => { seen.push(read()); });

	source.value = 2;
	stop();
	assert.equal(host.dump(), '<text>"2"</text>');
	assert.deepEqual(seen, ["代わり", "2"]);
});

test("一度失敗した副作用は、依存が変わるともう一度動く", () => {
	const value = state(0);
	const seen: number[] = [];
	const stop = effect(() => {
		if (value.value === 1) {
			throw new Error("失敗");
		}

		seen.push(value.value);
	});

	assert.throws(() => { value.value = 1; }, /失敗/);
	value.value = 2;
	stop();
	value.value = 3;
	assert.deepEqual(seen, [0, 2]);
});

test("最初の実行で失敗した副作用は、解除できない購読を残さない", () => {
	const value = state(0);
	let calls = 0;

	assert.throws(() => effect(() => {
		calls++;
		throw new Error(`失敗${value.value}`);
	}), /失敗0/);
	value.value = 1;
	assert.equal(calls, 1);
});

test("後始末や副作用が失敗しても、同じ描画の残りを実行する", () => {
	const shown = state(true);
	const log: string[] = [];

	/** 後始末で失敗する。 */
	function Broken(): VNode {
		useEffect(() => () => { throw new Error("後始末"); }, []);
		return jsx(Text, { children: "a" });
	}
	/** 正しく片付ける。 */
	function Good(): VNode {
		useEffect(() => () => { log.push("解除"); }, []);
		return jsx(Text, { children: "b" });
	}
	/** 開始時に失敗する。 */
	function Failing(): VNode {
		useEffect(() => { throw new Error("開始"); }, []);
		return jsx(Text, { children: "c" });
	}
	/** 正しく始まる。 */
	function Started(): VNode {
		useEffect(() => { log.push("開始"); }, []);
		return jsx(Text, { children: "d" });
	}
	/** 二組の部品を入れ替える。 */
	function App(): VNode {
		return jsx(View, { children: shown.value
			? [jsx(Broken, {}, 1), jsx(Good, {}, 2)]
			: [jsx(Failing, {}, 3), jsx(Started, {}, 4)] });
	}
	render(jsx(App, {}));

	assert.throws(() => { shown.value = false; }, (error: unknown) => {
		assert(error instanceof AggregateError);
		assert.deepEqual(error.errors.map((item) => item.message), ["後始末", "開始"]);
		assert.match(error.message, /後始末\n.*開始/);
		return true;
	});
	assert.deepEqual(log, ["解除", "開始"]);
	assert.match(host.dump(), /"c".*"d"/);
});

test("前回の後始末が失敗しても、次の副作用を始め、後始末を繰り返さない", () => {
	const value = state(0);
	const log: string[] = [];

	/** 値ごとに副作用をやり直す。 */
	function App(): VNode {
		const current = value.value;

		useEffect(() => {
			log.push(`開始${current}`);
			return () => {
				log.push(`解除${current}`);

				if (current === 0) {
					throw new Error("失敗");
				}
			};
		}, [current]);
		return jsx(Text, { children: current });
	}
	render(jsx(App, {}));

	assert.throws(() => { value.value = 1; }, /失敗/);
	value.value = 2;
	assert.deepEqual(log, ["開始0", "解除0", "開始1", "解除1", "開始2"]);
});

test("一つの購読が失敗しても、ほかの購読と画面の更新を続ける", () => {
	const source = state(0);
	const copy = state(0);
	const log: number[] = [];

	/** 二つ目の購読が書いた値を表示する。 */
	function App(): VNode {
		return jsx(Text, { children: copy.value });
	}
	render(jsx(App, {}));
	const stops = [
		effect(() => {
			if (source.value) {
				throw new Error("購読");
			}
		}),
		effect(() => {
			copy.value = source.value * 10;
			log.push(source.value);
		}),
	];

	assert.throws(() => { source.value = 1; }, /購読/);
	assert.deepEqual(log, [0, 1]);
	assert.equal(host.dump(), '<text>"10"</text>');
	stops.forEach((stop) => stop());
});

test("batch の処理が失敗しても、それまでの変更を反映して元の例外を伝える", () => {
	const value = state("前");

	/** 値を表示する。 */
	function App(): VNode {
		return jsx(Text, { children: value.value });
	}
	render(jsx(App, {}));

	assert.throws(() => batch(() => {
		value.value = "後";
		throw new Error("途中");
	}), /^Error: 途中$/);
	assert.equal(host.dump(), '<text>"後"</text>');
});

test("onInput が失敗しても、入力欄をアプリの値に戻す", () => {
	/** 必ず失敗する入力欄。 */
	function App(): VNode {
		return jsx(Input, { value: "元", onInput: () => { throw new Error("入力"); } });
	}
	render(jsx(App, {}));
	const input = host.root!;

	input.props.value = "元の";

	assert.throws(() => host.emit(input.id, "input", { value: "元の" }), /入力/);
	assert.equal(input.props.value, "元");
});

test("初期値の種類が配列、オブジェクト、日付の間で変わったら、その状態だけを作り直す", () => {
	/** ファイルの保存を再現する。 */
	function load(initial: unknown, show: (value: any) => string): void {
		const App = () => {
			const changed = state<unknown>(initial, "changed");
			const kept = state(0, "kept");

			kept.value ||= 7;
			return jsx(Text, { children: `${show(changed.value)} ${kept.value}` });
		};

		__velixStart(Object.assign(App, { $$velix: "recovery#App" }), "recovery");
	}
	load([1, 2], (value) => value.join("・"));
	load({ name: "月" }, (value) => value.name);
	assert.equal(host.dump(), '<text>"月 7"</text>');
	load(new Date(0), (value) => value.toISOString().slice(0, 4));
	assert.equal(host.dump(), '<text>"1970 7"</text>');
});
