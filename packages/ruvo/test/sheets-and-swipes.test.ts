// 引いて動かす面と行、押して開くメニュー、ページ、小さな表示の部品の振る舞いを検証する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { installMockHost } from "./mock-host.ts";
import type { MockNode } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;
const commit = engine.commit.bind(engine);
let requests: { id: number; request: any }[] = [];
let calls: unknown[][] = [];

/** OS の表示の依頼と要素への命令は取り出し、画面の変更だけを代役に渡す。 */
engine.commit = (ops: any[][]) => {
	requests.push(...ops.filter((op) => op[0] === "dialog").map((op) => ({ id: op[1], request: op[2] })));
	calls.push(...ops.filter((op) => op[0] === "command"));
	commit(ops.filter((op) => op[0] !== "dialog" && op[0] !== "command"));
};

const {
	Accordion, Avatar, Badge, BottomSheet, Chip, DatePicker, MenuButton, Pager, Popover, render,
	SearchBar, Select, SwipeActions, TimePicker, Tooltip,
} = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { detentHeight, settle } = await import("ruvo/bottom-sheet");
const { resist } = await import("ruvo/swipe-actions");
const { beside } = await import("ruvo/popover");
const { initials } = await import("ruvo/display");

host.emit(0, "viewport", { width: 400, height: 800 });

/** 描き直しを待つ。 */
const drawn = (delay = 0) => new Promise((resolve) => setTimeout(resolve, delay));

/** クラスを持つ要素を探す。 */
const has = (name: string) => (node: MockNode) =>
	String(node.props.class ?? "").split(" ").includes(name);
const find = (name: string) => host.find(has(name));

/** 要素の位置を調べる命令に答える。 */
async function measured(x: number, y: number, width: number, height: number): Promise<void> {
	for (const [, id, , token] of calls.splice(0).filter((call) => call[2] === "measure")) {
		host.emit(id as number, "measured", { token, x, y, width, height, pageX: x, pageY: y });
	}

	await drawn();
}

/** 要素の上で指を動かす。`steps` は始めの位置からの移動量で、最後の位置で離す。 */
function swipe(node: MockNode, steps: [number, number][]): void {
	const send = (type: string, x: number, y: number, time: number, on: boolean) =>
		host.emit(node.id, type, {
			x, y, offsetX: x, offsetY: y, time, pointerId: 1, pointerType: "touch",
			pressed: on, primary: true, isPrimary: true, buttons: on ? 1 : 0, width: 300, height: 60,
		});

	send("pointerdown", 200, 200, 0, true);
	steps.forEach(([dx, dy], index) => send("pointermove", 200 + dx, 200 + dy, (index + 1) * 100, true));

	const [dx, dy] = steps[steps.length - 1]!;

	send("pointerup", 200 + dx, 200 + dy, (steps.length + 2) * 100, false);
}

test("シートの高さは画面を超えず、離した位置と速さから止まる高さを選ぶ", () => {
	assert.equal(detentHeight("auto", 240, 800), 240);
	assert.equal(detentHeight("auto", 2000, 800), 800);
	assert.equal(detentHeight("half", 0, 800), 400);
	assert.equal(detentHeight(0.25, 0, 800), 200);
	assert.equal(detentHeight(320, 0, 800), 320);

	assert.equal(settle([400, 800], 700, 0, true), 1);
	assert.equal(settle([400, 800], 700, 1.5, true), 0);
	assert.equal(settle([400, 800], 150, 0, true), -1);
	assert.equal(settle([400, 800], 150, 0, false), 0);
});

test("BottomSheet は背景と Escape で閉じ、動きが終わってから消える", async () => {
	let closed = 0;
	const sheet = (visible: boolean) => jsx("view", {
		children: jsx(BottomSheet, {
			visible, onClose: () => closed++, children: jsx("text", { children: "中身" }),
		}),
	});

	render(sheet(true));
	await drawn();
	host.emit(find("ruvo-bottom-sheet").id, "click", { x: 0, y: 0 });
	assert.equal(closed, 0);
	host.emit(find("ruvo-bottom-sheet-overlay").id, "click", { x: 0, y: 0 });
	host.emit(find("ruvo-bottom-sheet-overlay").id, "keydown", { key: "Escape" });
	assert.equal(closed, 2);

	render(sheet(false));
	await drawn();
	assert.ok(has("ruvo-leaving")(find("ruvo-bottom-sheet-overlay")));
	await drawn(320);
	assert.throws(() => find("ruvo-bottom-sheet"));
});

test("BottomSheet は中身の高さに合わせ、下へ引くと閉じる", async () => {
	let closed = 0;

	render(jsx("view", {
		children: jsx(BottomSheet, { visible: true, onClose: () => closed++, children: null }),
	}));
	await drawn();
	host.emit(find("ruvo-bottom-sheet-grip").id, "layout", { x: 0, y: 0, width: 300, height: 24 });
	host.emit(find("ruvo-bottom-sheet-content").id, "layout", { x: 0, y: 0, width: 300, height: 176 });
	await drawn();
	assert.match(String(find("ruvo-bottom-sheet").props.style), /height: 200px/);
	swipe(find("ruvo-bottom-sheet-grip"), [[0, 60], [0, 150]]);
	assert.equal(closed, 1);
});

test("引いた量は、ボタンのない側では 0、先では重くなる", () => {
	assert.equal(resist(50, 0, 80, false), 0);
	assert.equal(resist(-50, 0, 80, false), -50);
	assert.equal(resist(-180, 0, 80, false), -100);
	assert.equal(resist(-180, 0, 80, true), -180);
});

test("SwipeActions は引くと開き、大きく引くと端の操作を行う", async () => {
	const ran: string[] = [];
	const opened: unknown[] = [];

	render(jsx("view", {
		children: jsx(SwipeActions, {
			trailing: [
				{ label: "保管", onPress: () => ran.push("保管") },
				{ label: "削除", destructive: true, onPress: () => ran.push("削除") },
			],
			onOpenChange: (side: unknown) => opened.push(side),
			children: jsx("text", { children: "行" }),
		}),
	}));

	const row = find("ruvo-swipe");

	host.emit(row.id, "layout", { x: 0, y: 0, width: 300, height: 60 });
	swipe(row, [[-20, 0], [-130, 0]]);
	await drawn();
	assert.match(String(find("ruvo-swipe-trailing").props.style), /width: 160px/);
	host.emit(find("ruvo-swipe-cover").id, "click", { x: 0, y: 0 });
	await drawn();
	assert.match(String(find("ruvo-swipe-trailing").props.style), /width: 0px/);
	assert.deepEqual([opened, ran], [["trailing", null], []]);

	swipe(row, [[-20, 0], [-230, 0]]);
	assert.deepEqual(ran, ["削除"]);
	host.emit(row.id, "accessibilityaction", { actionName: "ruvo-swipe-0" });
	assert.deepEqual(ran, ["削除", "保管"]);
	// 縦の動きでは開かない。
	swipe(row, [[-10, 60], [-20, 140]]);
	await drawn();
	assert.match(String(find("ruvo-swipe-trailing").props.style), /width: 0px/);
});

test("MenuButton と Select は OS のメニューを開き、ないときは Ruvo が描く", async () => {
	const picked: string[] = [];
	const menu = jsx(MenuButton, {
		items: [{ label: "写す", checked: true, onPress: () => picked.push("写す") }],
		children: "開く",
	});

	engine.hostInfo = { ...engine.hostInfo, dialogs: { alert: true, sheet: true, menu: true } };
	render(menu);
	host.emit(host.find((node) => node.tag === "button").id, "click", { x: 0, y: 0 });
	await measured(30, 40, 50, 20);

	const [first] = requests.splice(0);

	assert.deepEqual(first!.request.at, [30, 64]);
	assert.equal(first!.request.buttons[0].checked, true);
	host.emit(0, "dialog", { id: first!.id, button: 0, text: "" });
	assert.deepEqual(picked, ["写す"]);

	render(jsx(Select, {
		value: "b", options: [{ value: "a", label: "A" }, { value: "b", label: "B" }],
		onChange: (value: string) => picked.push(value),
	} as never));
	host.emit(host.find((node) => "aria-expanded" in node.props).id, "click", { x: 0, y: 0 });
	await measured(30, 40, 50, 20);

	const [second] = requests.splice(0);

	assert.deepEqual(second!.request.buttons.map((item: any) => item.checked), [false, true]);
	host.emit(0, "dialog", { id: second!.id, button: 0, text: "" });
	assert.deepEqual(picked, ["写す", "a"]);

	engine.hostInfo = { ...engine.hostInfo, dialogs: undefined };
	render(jsx("view", { children: menu }));
	host.emit(host.find((node) => node.tag === "button").id, "click", { x: 0, y: 0 });
	await measured(30, 40, 50, 20);
	assert.equal(requests.length, 0);
	assert.match(host.dump(find("ruvo-menu-item")), /✓ 写す/);
});

test("DatePicker と TimePicker は OS の選択画面を開き、決めた値だけを知らせる", async () => {
	const picked: string[] = [];
	const change = (value: string) => picked.push(value);
	const press = () => host.emit(host.find((node) => node.tag === "button").id, "click", { x: 0, y: 0 });
	const support = (steps: boolean) => {
		engine.hostInfo = { ...engine.hostInfo, dialogs: { date: true, time: true, steps } };
	};

	support(true);
	render(jsx(DatePicker, {
		value: "2026-03-20", minimumDate: "2026-03-10", maxYear: 2027, onChange: change,
	}));
	press();
	press();

	const days = requests.splice(0);

	assert.equal(days.length, 1);
	assert.deepEqual(days[0]!.request.moment, {
		value: "2026-03-20", min: "2026-03-10", max: "2027-12-31", step: undefined,
	});
	host.emit(0, "dialog", { id: days[0]!.id, button: 0, text: "2026-03-25" });
	press();
	host.emit(0, "dialog", { id: requests.splice(0)[0]!.id, button: 1, text: "2026-03-25" });
	assert.deepEqual(picked, ["2026-03-25"]);

	const time = (minuteStep: number) => {
		render(jsx("view", { children: jsx(TimePicker, { value: "09:30", minuteStep, onChange: change }) }));
	};

	time(15);
	press();
	assert.equal(requests.splice(0)[0]!.request.moment.step, 15);

	// 刻みを扱えない OS と、60 を割り切れない刻みでは Ruvo が描く。
	support(false);
	render(jsx("text", { children: "" }));
	requests = [];
	time(15);
	press();
	assert.equal(requests.length, 0);
	support(true);
	time(7);
	press();
	assert.equal(requests.length, 0);
	engine.hostInfo = { ...engine.hostInfo, dialogs: undefined };
});

test("Pager は止まったページを知らせ、番号が変わるとそこへ動く", async () => {
	const pages: number[] = [];
	const pager = (index: number) => jsx(Pager, {
		index, onChange: (next: number) => pages.push(next), indicator: true,
		children: [jsx("text", { children: "1" }), jsx("text", { children: "2" })],
	});

	render(pager(0));
	host.emit(find("ruvo-pager-pages").id, "layout", { x: 0, y: 0, width: 300, height: 100 });
	await drawn();
	assert.equal(find("ruvo-page").props.style, "width: 100%");
	calls = [];
	render(pager(1));
	await drawn();
	assert.deepEqual(calls.splice(0).map((call) => call.slice(2)), [["scrollTo", 300, null, true]]);
	flip(300, 0);
	assert.deepEqual(pages, [0]);
});

test("Pager は初回の計測と回転でページを再評価せず、指定のページを表示する", async () => {
	let renders = 0;
	/** ページの内容を作った回数を記録する。 */
	const Page = () => {
		renders++;
		return jsx("text", { children: "予定" });
	};

	render(jsx(Pager, {
		index: 1,
		children: [jsx(Page, {}), jsx(Page, {}), jsx(Page, {})],
	}, "calendar"));
	await drawn();
	calls = [];

	const id = find("ruvo-pager-pages").id;

	for (const width of [362, 700]) {
		host.emit(id, "layout", { x: 0, y: 0, width, height: 100 });
		await drawn();
		assert.deepEqual(calls.splice(0).map((call) => call.slice(2)), [
			["scrollTo", width, null, false],
		]);
		assert.equal(renders, 3);
	}
});

/** 指で横へ引き、`from` で離して `to` で止まった通知を送る。 */
function flip(from: number, to: number, id = find("ruvo-pager-pages").id): void {
	host.emit(id, "scrollbegindrag", { left: from, top: 0 });
	host.emit(find("ruvo-pager-pages").id, "scroll", { left: from, top: 0 });
	host.emit(id, "scrollenddrag", { left: from, top: 0 });

	if (to !== from) {
		host.emit(find("ruvo-pager-pages").id, "scroll", { left: to, top: 0 });
	}
}

/** 幅 300 の枠で、`count` 枚のページを出す。 */
async function paging(index: number, count: number, onChange: (next: number) => void) {
	const pager = (at: number, total: number) => jsx(Pager, {
		index: at, onChange,
		children: Array.from({ length: total }, (_, page) => jsx("view", {
			class: "inside", children: jsx("text", { children: String(page) }),
		}, page)),
	});

	render(jsx("text", { children: "" }));
	render(pager(index, count));
	host.emit(find("ruvo-pager-pages").id, "layout", { x: 0, y: 0, width: 300, height: 100 });
	await drawn();
	calls = [];

	return async (at: number, total: number) => {
		render(pager(at, total));
		await drawn();
	};
}

/** 送った `scrollTo` の横の位置。 */
const moves = () => calls.splice(0).filter((call) => call[2] === "scrollTo").map((call) => call[3]);

test("Pager は離した位置でなく、止まったページを知らせる", async () => {
	const pages: number[] = [];
	const draw = await paging(0, 3, (next) => pages.push(next));

	// 短く払う: 離した位置は手前でも、次のページで止まる。
	flip(80, 300);
	assert.deepEqual(pages, [1]);
	await draw(1, 3);

	// 半分を越えて離しても戻ったら、知らせない。
	flip(500, 300);
	assert.deepEqual(pages, [1]);
});

test("Pager は親が番号を変えなければ、元のページに戻す", async () => {
	await paging(0, 2, () => {});
	flip(200, 300);
	await drawn();
	assert.deepEqual(moves(), [0]);
});

test("Pager はページの中のスクロールを、ページめくりと数えない", async () => {
	const pages: number[] = [];

	await paging(1, 3, (next) => pages.push(next));

	const inner = find("inside").id;

	host.emit(inner, "scrollbegindrag", { left: 0, top: 0 });
	host.emit(inner, "scroll", { left: 0, top: 40 });
	host.emit(inner, "scrollenddrag", { left: 0, top: 40 });
	host.emit(inner, "momentumscrollend", { left: 0, top: 90 });
	assert.deepEqual(pages, []);
});

test("Pager はページが後から増えても、今の番号のページを出す", async () => {
	const draw = await paging(2, 0, () => {});

	await draw(2, 3);
	assert.deepEqual(moves(), [600]);
});

test("Popover は指す要素のそばに開き、画面の広い側へ伸びる", async () => {
	assert.deepEqual(beside({ x: 300, y: 20, width: 40, height: 20 }, 400, 800), {
		right: "60px", top: "48px", "max-width": "332px", "max-height": "744px",
	});

	let closed = 0;

	render(jsx(Popover, {
		visible: true, onClose: () => closed++, content: jsx("text", { children: "中" }),
		children: jsx("text", { children: "指す" }),
	}));
	await measured(30, 40, 50, 20);
	assert.match(String(find("ruvo-popover").props.style), /left: 30px/);
	host.emit(find("ruvo-menu-overlay").id, "click", { x: 0, y: 0 });
	assert.equal(closed, 1);
});

test("表示の部品は、名前、件数、開閉、入力の消去を扱う", async () => {
	assert.equal(initials("Ada King Lovelace"), "AL");
	assert.equal(initials("太郎"), "太");
	assert.equal(initials("  "), "");

	render(jsx(Avatar, { name: "Ada Lovelace", src: "a.png" }));
	host.emit(find("ruvo-avatar-image").id, "error", {});
	await drawn();
	assert.match(host.dump(), /"AL"/);

	render(jsx(Badge, { value: 120 }));
	assert.match(host.dump(), /"99\+"/);
	render(jsx(Badge, { value: 0 }));
	assert.throws(() => find("ruvo-badge"));

	const seen: unknown[] = [];

	render(jsx(Accordion, {
		title: "質問", onChange: (open: boolean) => seen.push(open),
		children: jsx("text", { children: "答え" }),
	}));
	assert.doesNotMatch(host.dump(), /答え/);
	host.emit(find("ruvo-accordion-header").id, "click", { x: 0, y: 0 });
	await drawn();
	assert.match(host.dump(), /答え/);

	render(jsx(SearchBar, { value: "ab", onChange: (value: string) => seen.push(value) }));
	host.emit(find("ruvo-chip-remove").id, "click", { x: 0, y: 0 });
	render(jsx(Chip, { label: "札", onRemove: () => seen.push("除く") }));
	host.emit(find("ruvo-chip-remove").id, "click", { x: 0, y: 0 });
	assert.deepEqual(seen, [true, "", "除く"]);
});

/** 開閉する一行だけの画面を描く。 */
function swipeRow(opened: unknown[]): void {
	render(jsx("view", {
		children: [
			jsx(SwipeActions, {
				trailing: [{ label: "削除", onPress: () => {} }],
				onOpenChange: (side: unknown) => opened.push(side),
				children: jsx("text", { children: "行" }),
			}),
			jsx("view", { class: "outside" }),
		],
	}));
	host.emit(find("ruvo-swipe").id, "layout", { x: 0, y: 0, width: 300, height: 60 });
}

/** 指一本の通知を送る。 */
const finger = (id: number, type: string, x: number, pointerId: number) =>
	host.emit(id, `pointer${type}`, { pointerId, pointerType: "touch", x, y: 0 });

test("SwipeActions は、触れた覆いが消えても引き戻せて、外に触れても閉じる", async () => {
	const opened: unknown[] = [];

	swipeRow(opened);
	swipe(find("ruvo-swipe"), [[-20, 0], [-70, 0]]);
	await drawn();

	// 覆いは引き始めると消える。Engine は続きを残った親に届ける。
	const cover = find("ruvo-swipe-cover");

	finger(cover.id, "down", 200, 8);
	finger(cover.id, "move", 220, 8);
	await drawn();
	assert.throws(() => find("ruvo-swipe-cover"));
	finger(find("ruvo-swipe-content").id, "move", 270, 8);
	finger(find("ruvo-swipe-content").id, "up", 270, 8);
	await drawn();
	assert.deepEqual(opened, ["trailing", null]);
	assert.match(String(find("ruvo-swipe-content").props.style), /translateX\(0px\)/);

	swipe(find("ruvo-swipe"), [[-20, 0], [-70, 0]]);
	await drawn();
	finger(find("outside").id, "down", 10, 9);
	finger(find("outside").id, "up", 10, 9);
	await drawn();
	assert.deepEqual(opened, ["trailing", null, "trailing", null]);
});

test("触れた要素が画面ごと消えても、次に引いた行は離すと止まる", async () => {
	const opened: unknown[] = [];

	render(jsx("view", { class: "old" }));
	const old = find("old").id;

	finger(old, "down", 10, 21);
	render(jsx("text", { children: "次" }));
	finger(old, "up", 10, 21);
	swipeRow(opened);
	swipe(find("ruvo-swipe"), [[-20, 0], [-70, 0]]);
	await drawn();
	assert.deepEqual(opened, ["trailing"]);
});

test("押すときの指の小さな揺れは、シートも行も操作として取り上げない", async () => {
	const opened: unknown[] = [];
	let closed = 0;

	swipeRow(opened);

	const row = find("ruvo-swipe");

	swipe(row, [[-6, 0]]);
	await drawn();
	assert.deepEqual(opened, []);
	assert.match(String(find("ruvo-swipe-content").props.class), /ruvo-swipe-moving/);

	render(jsx("view", {
		children: jsx(BottomSheet, {
			visible: true, detents: [300, 600], onClose: () => closed++, children: null,
		}),
	}));
	await drawn();

	const sheet = find("ruvo-bottom-sheet");
	const send = (type: string, y: number, time: number) => host.emit(sheet.id, type, {
		x: 200, y, offsetX: 200, offsetY: y, time, pointerId: 1, pointerType: "touch",
	});

	send("pointerdown", 500, 0);
	send("pointermove", 494, 100);
	await drawn();
	assert.match(String(find("ruvo-bottom-sheet").props.style), /height: 300px/);
	assert.doesNotMatch(String(find("ruvo-bottom-sheet").props.style), /transition/);
	send("pointerup", 494, 200);
});

test("SwipeActions は、開いた後に無効になるか操作が減ると、残らずに動く", async () => {
	const opened: unknown[] = [];
	const row = (disabled: boolean, labels: string[]) => jsx("view", {
		children: jsx(SwipeActions, {
			disabled,
			trailing: labels.map((label) => ({ label, onPress: () => {} })),
			onOpenChange: (side: unknown) => opened.push(side),
			children: jsx("text", { children: "行" }),
		}),
	});
	const width = () => String(find("ruvo-swipe-content").props.style);
	const open = () => swipe(find("ruvo-swipe"), [[-20, 0], [-130, 0]]);

	render(row(false, ["保管", "削除"]));
	open();
	await drawn();
	assert.match(width(), /-160px/);
	render(row(false, ["保管"]));
	await drawn();
	assert.match(width(), /-80px/);
	render(row(true, ["保管"]));
	await drawn();
	assert.match(width(), /\(0px\)/);
	render(row(false, ["保管"]));
	open();
	await drawn();
	render(row(false, []));
	await drawn();
	assert.match(width(), /\(0px\)/);
	assert.deepEqual(opened, ["trailing", null, "trailing", null]);
});

test("BottomSheet は引いている途中で閉じられたら、下へ消え、閉じる通知をしない", async () => {
	let closed = 0;
	const sheet = (visible: boolean) => jsx("view", {
		children: jsx(BottomSheet, {
			visible, detents: [300], onClose: () => closed++, children: null,
		}),
	});

	render(sheet(true));
	await drawn();

	const grip = find("ruvo-bottom-sheet-grip");
	const send = (type: string, y: number, time: number) => host.emit(grip.id, type, {
		x: 200, y, offsetX: 200, offsetY: y, time, pointerId: 1, pointerType: "touch",
	});

	send("pointerdown", 500, 0);
	send("pointermove", 520, 100);
	send("pointermove", 700, 200);
	await drawn();
	render(sheet(false));
	await drawn();

	const style = String(find("ruvo-bottom-sheet").props.style);

	assert.match(style, /translateY\(100%\)/);
	assert.doesNotMatch(style, /transition: none/);
	send("pointerup", 700, 300);
	assert.equal(closed, 0);
	await drawn(320);
});

test("Tooltip は、位置が分かる前に指を離すと出ない", async () => {
	calls = [];
	render(jsx(Tooltip, { label: "説明", children: jsx("text", { children: "指す" }) }));
	host.emit(host.root!.id, "longpress", { x: 0, y: 0 });
	host.emit(host.root!.id, "pressout", {});
	await measured(30, 40, 50, 20);
	assert.throws(() => find("ruvo-tooltip"));
});
