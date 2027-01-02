// 日時の欄の装飾と OS の選択画面を両立し、手動の一覧の指定も守ることを調べる。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
const requests: { id: number; kind: string; moment: Record<string, unknown> }[] = [];

/** OS の選択画面を開く依頼だけを取り出す。 */
engine.commit = (ops: any[][]): void => {
	for (const [op, id, request] of ops) {
		if (op === "dialog") {
			requests.push({ id, ...request });
		}
	}

	commit(ops.filter(([op]) => op !== "dialog"));
};

const { DatePicker, DateTimePicker, MultiDatePicker, TimePicker, render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const styles = {
	trigger: { borderColor: "var(--accent)", borderRadius: 16 },
	band: { background: "var(--accent-soft)" },
};
const dialogs = { date: true, time: true, steps: true };
const support = { width: 0, height: 360, options: [] };

/** 同じクラスの部分を順に集める。 */
function all(name: string, node: MockNode | null = host.root): MockNode[] {
	if (!node) {
		return [];
	}

	const own = String(node.props.class ?? "").split(" ").includes(name) ? [node] : [];

	return [...own, ...node.children.flatMap((child) => all(name, child))];
}

test("iOS では欄の角を丸めても日時を標準の画面で選べ、背後の暦も残る", () => {
	const picked: string[] = [];

	engine.hostInfo = { name: "ios", dialogs, controls: { days: support } };
	render(jsx("view", {
		children: [
			jsx(DateTimePicker, {
				styles, value: "2026-04-01T09:00", onChange: (value: string) => picked.push(value),
				minimumDate: "2026-04-01T08:00", maximumDate: "2026-04-03", minuteStep: 15,
			}),
			jsx(MultiDatePicker, { value: [] }),
		],
	}));

	const fields = all("ruvo-select-trigger");
	const calendar = all("ruvo-date")[0]!;

	assert.equal(fields.length, 2);
	assert.match(String(fields[0]!.props.style), /border-radius: ?16px/);
	assert.equal(JSON.parse(String(calendar.props["data-control"])).kind, "days");

	for (const field of fields) {
		host.emit(field.id, "click", { x: 0, y: 0 });
		assert.equal(all("ruvo-select-list").length, 0);
		assert.equal(all("ruvo-date")[0]!.id, calendar.id);

		const next = requests.shift()!;
		const date = field === fields[0];

		assert.equal(next.kind, date ? "date" : "time");

		if (date) {
			assert.equal(next.moment.min, "2026-04-01");
			assert.equal(next.moment.max, "2026-04-03");
		} else {
			assert.equal(next.moment.step, 15);
		}

		host.emit(0, "dialog", { id: next.id, button: 1, text: date ? "2026-04-02" : "07:30" });
	}

	assert.deepEqual(picked, ["2026-04-02T09:00", "2026-04-01T08:00"]);
});

test("iOS で日付と時刻を別々に使うときも開く欄のクラスを保つ", () => {
	engine.hostInfo = { name: "ios", dialogs };

	for (const picker of [DatePicker, TimePicker]) {
		render(jsx(picker, { classNames: { trigger: "mine" } }));
		assert.equal(all("mine").length, 1);
		host.emit(all("mine")[0]!.id, "click", {});
		const next = requests.shift()!;

		assert.equal(next.kind, picker === DatePicker ? "date" : "time");
		host.emit(0, "dialog", { id: next.id, button: 0 });
	}
});

test("手動の指定、一覧の装飾、iOS 以外の表示を変更しない", () => {
	engine.hostInfo = { name: "ios", dialogs };

	for (const given of [
		{ styles, native: false },
		{ styles: { ...styles, option: { color: "red" } } },
		{ classNames: { list: "mine" } },
	]) {
		render(jsx(DateTimePicker, given));
		assert.equal(all("ruvo-select-trigger").length, 5);
	}

	render(jsx(DatePicker, { display: "graphical", styles: { day: { color: "red" } } }));
	assert.ok(all("ruvo-calendar-day").length >= 28);
	engine.hostInfo = { name: "android", dialogs };
	render(jsx(DateTimePicker, { styles }));
	assert.equal(all("ruvo-select-trigger").length, 5);
});

test("暦の読み上げは月と地域ごとに書式を共有し、日だけの変化では作り直さない", () => {
	const original = Intl.DateTimeFormat;
	let created = 0;

	Intl.DateTimeFormat = new Proxy(original, {
		construct(target, args) {
			created += 1;
			return Reflect.construct(target, args);
		},
	});

	try {
		const draw = (value: string): void => render(jsx(MultiDatePicker, { value: [value] }));

		engine.hostInfo = { locale: "ja-JP", controls: { days: support } };
		draw("2026-04-01");
		assert.match(String(all("ruvo-calendar-day")[0]!.props["aria-label"]), /2026年4月1日/);
		assert.ok(created <= 3, `${created} 個の書式を作成`);

		created = 0;
		draw("2026-04-02");
		assert.equal(created, 0);
		assert.equal(all("ruvo-calendar-day")[1]!.props["aria-pressed"], true);
		host.emit(all("ruvo-calendar-turn")[1]!.id, "click", {});
		assert.match(String(all("ruvo-calendar-day")[0]!.props["aria-label"]), /2026年5月1日/);
		assert.ok(created <= 3);

		engine.hostInfo = { ...engine.hostInfo, locale: "en-US" };
		draw("2026-04-02");
		assert.match(String(all("ruvo-calendar-day")[0]!.props["aria-label"]), /May 1, 2026/);
	} finally {
		Intl.DateTimeFormat = original;
	}
});

test("日時の field に対応する部品がなくても日付と時刻の欄を表示する", () => {
	const props = { display: "field", value: "2026-04-01T09:00", id: "start" };

	engine.hostInfo = { name: "ios", dialogs };
	render(jsx(DateTimePicker, props));
	assert.equal(all("ruvo-select-trigger").length, 2);
	assert.equal(host.dump().match(/id=start\b/g)?.length, 1);

	engine.hostInfo = { name: "macos", controls: { "datetime:field": support } };
	render(jsx(DateTimePicker, props));
	const spec = JSON.parse(String(all("ruvo-date-field")[0]!.props["data-control"]));

	assert.equal(spec.variant, "field");
	assert.equal(spec.text, props.value);

	render(jsx(DateTimePicker, { ...props, native: false }));
	assert.equal(all("ruvo-select-trigger").length, 5);
	assert.equal(all("ruvo-date-field").length, 0);
});

test("iOS 日時欄では指定した年だけを標準 Picker の上下限にする", () => {
	engine.hostInfo = { name: "ios", dialogs };
	for (const minYear of [undefined, 1980]) {
		render(jsx(DatePicker, { minYear }));
		host.emit(all("ruvo-select-trigger")[0]!.id, "click", { x: 0, y: 0 });
		const next = requests.shift()!;

		assert.equal(next.moment.min, minYear === undefined ? undefined : "1980-01-01");
		assert.equal(next.moment.max, undefined);
		host.emit(0, "dialog", { id: next.id, button: 0 });
		render(null);
	}
});
