// フォームと進行状況の部品が、役割と状態を持つ View になることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const {
	render, Checkbox, PageControl, Progress, Radio, SegmentedControl, Spinner, Stepper, Switch,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("Checkbox and Switch report the opposite value when pressed", () => {
	for (const [component, role] of [
		[Checkbox, "checkbox"],
		[Switch, "switch"],
	] as const) {
		const seen: boolean[] = [];
		const onChange = (checked: boolean) => seen.push(checked);

		render(jsx(component, { checked: false, onChange }));
		assert.equal(host.root!.props.role, role);
		assert.equal(host.root!.props["aria-checked"], false);
		assert.equal(host.root!.props.class, `ruvo-${role}`);
		host.emit(host.root!.id, "click");

		render(jsx(component, { checked: true, onChange }));
		assert.equal(host.root!.props["aria-checked"], true);
		assert.equal(host.root!.props.class, `ruvo-${role} ruvo-checked`);
		host.emit(host.root!.id, "click");

		assert.deepEqual(seen, [true, false]);
	}
});

test("Radio only selects, and the label follows the mark", () => {
	const seen: boolean[] = [];
	const onChange = (checked: boolean) => seen.push(checked);

	render(jsx(Radio, { checked: true, onChange }));
	host.emit(host.root!.id, "click");
	assert.deepEqual(seen, []);

	render(jsx(Radio, { checked: false, onChange, disabled: true, children: "A" }));
	host.emit(host.root!.id, "click");
	assert.deepEqual(seen, [true]);
	assert.equal(host.root!.props.disabled, true);
	assert.equal(host.root!.children[0].props.class, "ruvo-radio-mark");
	assert.equal(host.root!.children[1].text, "A");
});

test("Progress clamps the value and sizes the bar", () => {
	render(jsx(Progress, { value: 30, max: 60 }));
	assert.equal(host.root!.props.role, "progressbar");
	assert.equal(host.root!.props["aria-valuenow"], 30);
	assert.equal(host.root!.props["aria-valuemax"], 60);
	assert.equal(host.root!.children[0].props.style, "width: 50%");

	render(jsx(Progress, { value: 2 }));
	assert.equal(host.root!.props["aria-valuenow"], 1);
	assert.equal(host.root!.children[0].props.style, "width: 100%");

	render(jsx(Progress, { value: Number.NaN }));
	assert.equal(host.root!.children[0].props.style, "width: 0%");
});

test("Spinner is a progressbar without a value", () => {
	render(jsx(Spinner, { "aria-label": "読み込み中" }));

	const { props, children } = host.root!;

	assert.equal(props.role, "progressbar");
	assert.equal(props["aria-label"], "読み込み中");
	assert.equal(props.class, "ruvo-spinner");
	assert.equal(props["data-control"], undefined);
	assert.equal(children[0].tag, "canvas");
});

/** `run` の間だけ、OS の部品を持つホストとして動かす。 */
function withSystemControls(run: () => void): void {
	const engine = (globalThis as any).__ruvo;
	const before = engine.hostInfo;

	engine.hostInfo = {
		controls: {
			switch: { width: 51, height: 31, options: ["tint"] },
			segments: { width: 0, height: 32, options: [] },
			stepper: { width: 94, height: 32, options: [] },
			spinner: { width: 0, height: 0, options: ["tint"] },
		},
	};

	try {
		run();
	} finally {
		engine.hostInfo = before;
	}
}

test("a system control reports its changes to the app", () => withSystemControls(() => {
	const seen: unknown[] = [];
	const onChange = (value: unknown) => seen.push(value);
	const mark = () => host.root!.children[0];

	render(jsx(Switch, { checked: false, color: "#ff0000", onChange }));
	assert.deepEqual(JSON.parse(String(mark().props["data-control"])), {
		kind: "switch", value: 0, disabled: false, tint: "#ff0000",
	});
	assert.match(String(mark().props.style), /--ruvo-control-width: 51px/);
	host.emit(mark().id, "control", { phase: "change", value: 1 });
	// もう一致している値は知らせない。
	host.emit(mark().id, "control", { phase: "change", value: 0 });
	assert.deepEqual(seen, [true]);

	// OS の部品で変えられない色の指定と `native={false}` は、Ruvo が描く。
	render(jsx(Switch, { checked: false, thumbColor: "red", onChange }));
	assert.equal(mark().props["data-control"], undefined);
	render(jsx(Switch, { checked: false, native: false, onChange }));
	assert.equal(mark().props["data-control"], undefined);
	render(jsx(Checkbox, { checked: false, onChange }));
	assert.equal(mark().props["data-control"], undefined);
}));

test("SegmentedControl, Stepper and PageControl work drawn and native", () => {
	const seen: unknown[] = [];
	const onChange = (value: unknown) => seen.push(value);
	const run = () => {
		render(jsx(SegmentedControl, { options: ["日", { value: "w", label: "週" }], value: "日", onChange }));
		host.emit(host.root!.children[1].id, "click");
		host.emit(host.root!.children[0].id, "click");
		assert.deepEqual(seen.splice(0), ["w"]);
		render(jsx(Stepper, { value: 0.2, step: 0.1, max: 0.3, onChange }));
		host.emit(host.root!.children[2].id, "click");
		assert.deepEqual(seen.splice(0), [0.3]);
		render(jsx(PageControl, { count: 3, index: 1, onChange }));
		host.emit(host.root!.children[2].id, "click");
		assert.deepEqual(seen.splice(0), [2]);
	};

	run();
	withSystemControls(() => {
		run();
		render(jsx(Stepper, { value: 1, max: 1, onChange }));
		assert.equal(JSON.parse(String(host.root!.props["data-control"])).atMax, true);
		host.emit(host.root!.id, "control", { phase: "change", value: 1 });
		host.emit(host.root!.id, "control", { phase: "change", value: -1 });
		assert.deepEqual(seen.splice(0), [0]);
	});
});
