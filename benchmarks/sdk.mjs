// SDK のリスト生成・並べ替え・破棄および状態更新の CPU 時間を計測する。
// Rust への転送、レイアウトと画面描画は含めない。
import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";

let commands = 0;
globalThis.__velix = {
	/** ノードの具体的なデータは保持せず、命令数を記録する。 */
	commit(ops) {
		commands += ops.length;
	},
	/** ポインター入力を使わないベンチマークのため登録だけを受け付ける。 */
	onEvent(handler) {
		this.dispatch = handler;
	},
};
const { batch, render, state, Text, View } = await import("../packages/velix/src/index.ts");
const { jsx } = await import("../packages/velix/src/jsx-runtime.ts");

/** ウォームアップ後の時間をミリ秒で集計する。 */
function measure(name, action, repeat = 30) {
	const samples = [];

	for (let i = 0; i < repeat + 3; i++) {
		commands = 0;
		const start = performance.now();

		action(i);
		const elapsed = performance.now() - start;

		if (i >= 3) {
			samples.push(elapsed);
		}
	}

	samples.sort((a, b) => a - b);
	const mean = samples.reduce((total, n) => total + n, 0) / repeat;
	const median = (samples[Math.floor((repeat - 1) / 2)] + samples[Math.floor(repeat / 2)]) / 2;
	const p95 = samples[Math.ceil(repeat * 0.95) - 1];

	console.log(JSON.stringify({ name, repeat, mean, median, p95, commands }));
}

for (const count of [1000, 10000]) {
	const items = Array.from({ length: count }, (_, i) => jsx(Text, { children: i }, i));
	const reversed = items.toReversed();

	measure("mount-unmount-" + count, () => {
		render(jsx(View, { children: items }));
		render(jsx(View, {}));
	});
	render(jsx(View, { children: items }));
	measure("reverse-" + count, (i) => {
		render(jsx(View, { children: i % 2 ? items : reversed }));
	});
}

const n = state(0);
/** 一括操作中に描画が増えていないことも確かめる。 */
function Counter() {
	return jsx(Text, { children: n.value });
}
render(jsx(Counter, {}));
measure("batch-10000", () => {
	batch(() => {
		for (let i = 0; i < 10000; i++) {
			n.value++;
		}
	});
	assert.equal(commands, 1);
});

/** 毎回新しい JSX の見出しと一つの可変値を渡す。変更命令は末尾の一つだけになる。 */
function fixedLabels(count, value) {
	const labels = Array.from({ length: count }, (_, index) =>
		jsx(Text, { className: "label", children: "項目 " + index }, index),
	);

	labels.push(jsx(Text, { className: "value", children: value }, count));
	return jsx(View, { children: labels });
}

for (const count of [1000, 10000]) {
	render(fixedLabels(count, -1));
	measure("fixed-labels-" + count, (i) => {
		render(fixedLabels(count, i));
		assert.equal(commands, 1);
	});
}

/** 行ごとに独立した状態を読む部品を並べ、一行の変更と親からの再評価を分けて測る。 */
function componentRows(count) {
	const rows = Array.from({ length: count }, (_, index) => state(index));
	const title = state(0);
	let evaluations = 0;

	/** 自分の行の状態だけを読む。 */
	function Row({ index }) {
		evaluations++;
		return jsx(Text, { className: "label", children: rows[index].value });
	}

	/** 見出しの状態と、すべての行を並べる。 */
	function App() {
		evaluations++;
		return jsx(View, { children: [
			jsx(Text, { children: title.value }),
			rows.map((_, index) => jsx(Row, { index }, index)),
		] });
	}

	render(jsx(App, {}));

	for (const [name, target] of [["row", rows[count >> 1]], ["parent", title]]) {
		measure(`component-${name}-${count}`, (i) => {
			evaluations = 0;
			target.value = -1 - i;
			assert.equal(commands, 1);
		});

		console.log(JSON.stringify({ name: `component-${name}-${count}`, evaluations }));
	}
}

for (const count of [1000, 10000]) {
	componentRows(count);
}
