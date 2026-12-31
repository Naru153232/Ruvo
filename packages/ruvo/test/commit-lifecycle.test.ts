// 効果の開始中に別の画面へ移る場合と、描画失敗時に公開する値を確かめる。
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { onAppEvent, render, state, useEffect } = await import("ruvo");
const { Component, useLayoutEffect } = await import("ruvo/react");
const { jsx } = await import("ruvo/jsx-runtime");

beforeEach(() => render(null));

for (const hook of [useEffect, useLayoutEffect]) {
	for (const deps of [[], undefined]) {
		test(hook.name + " 開始中の破棄で予約と購読を両方外す " + (deps ? "依存あり" : "自動追跡"), () => {
			const log: string[] = [];

			/** 購読の解除関数を返す前に、後続の予約も含めて画面から外す。 */
			function Screen() {
				hook(() => {
					const off = onAppEvent("pause", () => { log.push("受信"); });

					render(null);

					return () => {
						log.push("解除");
						off();
					};
				}, deps);
				hook(() => { log.push("後続"); }, deps);

				return jsx("view", {});
			}

			render(Screen);
			render(Screen);
			host.emit(0, "pause");
			host.emit(0, "resume");
			assert.deepEqual(log, ["解除", "解除"]);
		});
	}
}

test("購読開始中の更新で置き換えた場合、新しい購読の解除関数を上書きしない", () => {
	const log: number[] = [];

	/** 最初の購読が完了する前に次の画面に移る。 */
	function Screen({ version }: { version: number }) {
		useEffect(() => {
			log.push(version);

			if (version === 1) {
				render(jsx(Screen, { version: 2 }));
			}

			return () => { log.push(-version); };
		}, [version]);

		return jsx("text", { children: version });
	}

	render(jsx(Screen, { version: 1 }));
	assert.deepEqual(log, [1, 2, -1]);
	render(null);
	assert.deepEqual(log, [1, 2, -1, -2]);
});

test("クラスの更新失敗後も表示中の属性と状態を読み、成功した描画でだけ更新を確定する", () => {
	const log: string[] = [];
	let fail = false;
	let instance: Reader;

	/** ボタンを押したときにクラスの現在の値を読む。 */
	class Reader extends Component<{ label: string }, { count: number }> {
		state = { count: 0 };

		/** 更新前の値も確定した描画に対応する。 */
		componentDidUpdate(props: Reader["props"], state: Reader["state"]): void {
			log.push("更新前" + props.label + state.count);
		}

		/** 属性と状態を表示し、押した時点でもう一度その値を読む。 */
		render() {
			instance = this;

			if (fail) {
				throw new Error("自身の失敗");
			}

			return jsx("button", {
				children: this.props.label + this.state.count,
				onPress: () => { log.push(this.props.label + this.state.count); },
			});
		}
	}

	/** クラスの評価が終わってから失敗させる。 */
	function Last({ broken }: { broken: boolean }): null {
		if (broken) {
			throw new Error("兄弟の失敗");
		}

		return null;
	}

	/** 二つの部品を同じ描画で更新する。 */
	function draw(label: string, broken = false): void {
		render(jsx("view", {
			children: [jsx(Reader as never, { label }), jsx(Last, { broken })],
		}));
	}

	draw("前");
	const button = host.find((node) => node.tag === "button");

	assert.throws(() => draw("後", true), /兄弟の失敗/);
	host.emit(button.id, "click");
	fail = true;
	assert.throws(() => {
		instance.setState(({ count }: Reader["state"]) => ({ count: count + 1 }), () => log.push("完了"));
	}, /自身の失敗/);
	fail = false;
	host.emit(button.id, "click");
	assert.match(host.dump(), /前0/);
	assert.deepEqual(log, ["前0", "前0"]);

	draw("後");
	assert.match(host.dump(), /後1/);
	assert.deepEqual(log, ["前0", "前0", "更新前前0", "完了"]);
	draw("次");
	assert.deepEqual(log.slice(3), ["完了", "更新前後1"]);
});

test("再利用する style の getter は一描画に一回だけ読み、前回の幅は読み直さない", () => {
	const width = state(10);
	let reads = 0;
	const style = {
		/** 同じオブジェクトで幅の変更を追跡する。 */
		get width() {
			reads++;
			return width.value;
		},
	};

	render(() => jsx("view", { style }));
	assert.match(host.dump(), /10px/);
	width.value = 20;
	assert.match(host.dump(), /20px/);
	assert.equal(reads, 2);
});
