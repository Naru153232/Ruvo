// 読み上げと文字入力が同じ要素を使い、切り替えた欄へ古い通知を渡さないことを確かめる。
import { test } from "node:test";
import assert from "node:assert/strict";
import { Accessibility, splitId } from "../../web/accessibility.js";
import { TextInput } from "../../web/text-input.js";

/** DOM のうち並び順、フォーカスとイベントに必要な部分だけを再現する。 */
class Element extends EventTarget {
	children = [];
	parent = null;
	attributes = new Map();
	style = {};
	id = "";
	moves = 0;

	/** テスト用の親要素の有無を接続状態とする。 */
	get isConnected() { return !!this.parent; }
	/** 同じ親の次の要素を得る。 */
	get nextElementSibling() {
		const siblings = this.parent.children;

		return siblings[siblings.indexOf(this) + 1] ?? null;
	}

	/** 親から取り外す。 */
	remove() {
		if (this.parent) {
			this.moves++;
			this.parent.children.splice(this.parent.children.indexOf(this), 1);
		}

		this.parent = null;
	}
	/** 位置を指定して要素を移動する。 */
	insertBefore(child, before) {
		child.remove();
		const index = before ? this.children.indexOf(before) : this.children.length;

		this.children.splice(index, 0, child);
		child.parent = this;
	}
	/** 末尾に要素を挿入する。 */
	append(child) { this.insertBefore(child, null); }
	/** 読み上げ用の属性を変更する。 */
	setAttribute(key, value) { this.attributes.set(key, value); }
	/** 読み上げ用の属性を確認する。 */
	getAttribute(key) { return this.attributes.get(key) ?? null; }
	/** 編集中を示す識別子を外す。 */
	removeAttribute(key) {
		if (key === "id") {
			this.id = "";
		}

		this.attributes.delete(key);
	}
	/** 実際のブラウザと同じく、フォーカスを変えると同期で通知する。 */
	focus() {
		if (this.disabled || document.activeElement === this) {
			return;
		}

		document.activeElement?.dispatchEvent(new Event("blur"));
		document.activeElement = this;
		this.dispatchEvent(new Event("focus"));
	}
}

class Field extends Element {
	value = "";
	selectionStart = 0;
	selectionEnd = 0;

	/** エンジンから受け取った選択位置を保持する。 */
	setSelectionRange(start, end) {
		this.selectionStart = start;
		this.selectionEnd = end;
	}
}

class Button extends Element {}

/** 1行の入力欄から種類が切り替わったかを見分ける。 */
class Multiline extends Field {}

/** テスト専用の DOM と通知先を用意する。終了時に既存の環境を復元する。 */
function setup(t) {
	const page = Object.assign(new EventTarget(), {
		body: new Element(), activeElement: null, hasFocus: () => true,
		/** 要素の種類に対応する代役を返す。 */
		createElement: (type) => type === "input" ? new Field() : type === "textarea" ? new Multiline()
			: type === "button" ? new Button() : new Element(),
	});
	const environment = { HTMLInputElement: Field, HTMLButtonElement: Button, document: page };

	for (const [key, value] of Object.entries(environment)) {
		const previous = Object.getOwnPropertyDescriptor(globalThis, key);

		Object.defineProperty(globalThis, key, { configurable: true, value });
		t.after(() => {
			if (previous) {
				Object.defineProperty(globalThis, key, previous);
			} else {
				Reflect.deleteProperty(globalThis, key);
			}
		});
	}

	const edits = [];
	const input = new TextInput(new Element(), {
		onEdit: (edit) => edits.push(edit), onBlur: () => {},
	});
	const actions = [];
	const access = new Accessibility((low, high) => {
		actions.push([low, high]);
		const field = access.editor(low, high);

		if (field) {
			input.start(field.value, [0, 0, 0, 0, 1, 20, 0, 0], field);
		}
	});

	return { edits, input, actions, access };
}

/** 表示中のテキスト欄の意味情報を作る。 */
function field(id, label, value = "") {
	return { id, label, value, role: "textbox", disabled: false, focused: false, bounds: [1, 2, 300, 50] };
}

test("同じ番号の入力欄で改行の可否が変わったときだけ欄を取り替える", (t) => {
	const { access, actions } = setup(t);
	const item = field("7", "メモ", "短い文");

	access.render([item]);
	const single = access.editor(7, 0);
	const long = { ...item, multiline: true, value: "長い文\nの続き" };

	access.render([long]);
	const multiline = access.editor(7, 0);

	assert.ok(multiline instanceof Multiline);
	assert.equal(multiline.value, long.value);
	assert.equal(single.isConnected, false);
	access.render([{ ...long, label: "長いメモ" }]);
	assert.equal(access.editor(7, 0), multiline);
	access.render([item]);
	assert.equal(multiline.isConnected, false);
	assert.equal(access.editor(7, 0).constructor, Field);
	multiline.dispatchEvent(new Event("focus"));
	assert.deepEqual(actions, []);
});

test("直接フォーカスした欄を再利用し、64 ビットの番号と未確定の入力を保つ", async (t) => {
	const { access, input, edits, actions } = setup(t);
	const item = field("18446744073709551615", "地名");

	access.update(JSON.stringify([item]));
	const target = access.editor(-1, -1);

	assert.equal(target.getAttribute("aria-label"), "地名");
	target.focus();
	assert.equal(input.element, target);
	assert.equal(document.activeElement, target);
	target.dispatchEvent(new Event("click"));
	assert.deepEqual(actions, [splitId(item.id)]);
	target.dispatchEvent(new Event("compositionstart"));
	target.value = "みなみ";
	target.setSelectionRange(3, 3);
	target.dispatchEvent(Object.assign(new Event("compositionupdate"), { data: "みなみ" }));
	target.dispatchEvent(new Event("input"));
	assert.deepEqual([edits[0].compositionStart, edits[0].compositionEnd], [0, 3]);
	access.update(JSON.stringify([{ ...item, focused: true }]));
	await Promise.resolve();
	input.start("", [0, 0, 0, 0, 1, 20, 0, 0], access.editor(-1, -1));
	assert.equal(target.value, "みなみ");
	assert.equal(target.selectionEnd, 3);
	target.dispatchEvent(new Event("compositionend"));
	assert.equal(edits.at(-1).compositionEnd, -1);
	input.stop();
	assert.equal(target.value, "みなみ");
});

test("入力先を替えたら前の欄の通知と無効な欄の操作を受け付けない", (t) => {
	const { access, input, edits, actions } = setup(t);
	const list = [field("1", "地名"), field("2", "時刻"), { ...field("3", "固定"), disabled: true }];

	access.render(list);
	const a = access.editor(1, 0);
	const b = access.editor(2, 0);

	a.focus();
	b.focus();
	assert.deepEqual(actions, [[1, 0], [2, 0]]);
	a.dispatchEvent(new Event("input"));
	b.value = "14時";
	b.dispatchEvent(new Event("input"));
	assert.deepEqual(edits.map((edit) => edit.value), ["14時"]);
	assert.equal(access.editor(3, 0), null);
	access.root.children[2].dispatchEvent(new Event("click"));
	assert.equal(actions.length, 2);
	input.stop();
	b.dispatchEvent(new Event("input"));
	assert.equal(edits.length, 1);
	access.render([]);
	assert.equal(access.editor(2, 0), null);
	a.dispatchEvent(new Event("click"));
	assert.equal(actions.length, 2);
});

test("前の説明文が変わっても編集中の欄を DOM から外さない", (t) => {
	const { access } = setup(t);
	const a = field("1", "地名");
	const b = field("2", "時刻");
	const intro = { ...field("3", "前の説明"), role: "text" };

	access.render([intro, a, b]);
	const target = access.editor(1, 0);

	target.focus();
	const changed = { ...intro, id: "4", label: "更新した説明" };

	access.render([changed, a, b]);
	access.render([b, a, changed]);
	assert.equal(target.moves, 0);
	assert.equal(access.root.children[1], target);
	assert.equal(access.root.children[0], access.editor(2, 0));
	assert.equal(access.root.children[2].textContent, changed.label);
});

test("非公開の値を通常欄へ渡さず、編集を終えると一時的な値を消す", (t) => {
	const { access, input, actions } = setup(t);

	access.render([field("1", "非公開", null), field("2", "表示名")]);
	const first = access.editor(1, 0);
	const second = access.editor(2, 0);

	assert.equal(first.type, "password");
	input.start("仮", [1, 1, 0, 0, 1, 20, 0, 1], first);
	assert.equal(first.type, "password");
	input.start("次", [1, 1, 0, 0, 1, 20, 0, 0], second);
	assert.equal(first.value, "");
	assert.equal(second.value, "次");
	assert.deepEqual(actions, []);
	input.start("補助", [2, 2, 5, 6, 1, 20, 0, 0], null);
	const fallback = input.element;

	assert.notEqual(fallback, first);
	assert.notEqual(fallback, second);
	input.stop();
	assert.equal(fallback.hidden, true);
	assert.equal(fallback.value, "");
});

test("階層のある一覧の行は、段階、開閉、選択を伝える", (t) => {
	const { access } = setup(t);
	const row = { ...field("1", "src"), value: null, role: "treeitem", pressable: true };

	access.render([
		{ ...row, level: 1, expanded: true },
		{ ...row, id: "2", level: 2, selected: false },
	]);
	const [branch, leaf] = access.root.children;

	assert.equal(branch.getAttribute("role"), "treeitem");
	assert.equal(branch.getAttribute("aria-level"), "1");
	assert.equal(branch.getAttribute("aria-expanded"), "true");
	assert.equal(branch.getAttribute("aria-selected"), null);
	assert.equal(leaf.getAttribute("aria-level"), "2");
	assert.equal(leaf.getAttribute("aria-selected"), "false");
	assert.equal(leaf.getAttribute("aria-expanded"), null);
});

test("押せる役割は種類が変わってもボタンとして操作でき、表示だけの役割は押せない", (t) => {
	const { access, actions } = setup(t);
	const item = (id, role, pressable) => ({ ...field(id, role + "の名前"), value: null, role, pressable });

	access.render([
		item("1", "checkbox", true),
		item("2", "button", true),
		item("3", "heading", false),
		{ ...item("4", "link", true), disabled: true },
		{ ...item("5", "tab", true), focused: true },
	]);
	const [checkbox, button, heading, link, tab] = access.root.children;

	assert.equal(checkbox.getAttribute("role"), "checkbox");
	assert.equal(checkbox.textContent, "checkboxの名前");
	assert.equal(button.getAttribute("role"), null);
	assert.equal(heading.getAttribute("role"), "heading");
	assert.equal(document.activeElement, tab);

	for (const element of access.root.children) {
		element.dispatchEvent(new Event("click"));
	}

	assert.equal(link.disabled, true);
	assert.deepEqual(actions, [[1, 0], [2, 0], [5, 0]]);
});

test("スライダーへ移ったらブラウザのフォーカスも移し、前のボタンに空白キーを渡さない", (t) => {
	const { access } = setup(t);
	const item = (id, role, pressable, focused) => ({ ...field(id, role), role, pressable, focused });

	access.render([item("1", "button", true, true), item("2", "slider", false, false)]);
	const [button, slider] = access.root.children;

	assert.equal(document.activeElement, button);

	access.render([item("1", "button", true, false), item("2", "slider", false, true)]);
	assert.equal(document.activeElement, slider);
	assert.equal(slider.tabIndex, -1);
});

test("長い読み上げ一覧の位置だけを変え、固定部分と要素の順序を保つ", async (t) => {
	const { access } = setup(t);
	const items = Array.from({ length: 104 }, (_, index) => ({
		id: String(index),
		role: "text",
		label: "行 " + index,
		bounds: [4, index * 18, 100, 18],
	}));

	access.update(JSON.stringify(items));
	assert.equal(access.shift(2, 102, 104, -71), false);
	await Promise.resolve();
	const before = [...access.root.children];
	const moves = before.map((element) => element.moves);

	// 長く進めたときに全行を移動用のレイヤーとして予約せず、折り返しても同じ要素を保つ。
	assert.notEqual(access.root.style.willChange, "transform");

	for (const offset of [-71, -48.25, -7200, -19200.5, 26, 9600.75]) {
		assert.equal(access.shift(2, 102, 104, offset), true);
		assert.equal(access.root.style.transform, `translateY(${offset}px)`);
		assert.equal(before[2].style.top, "36px");
		assert.equal(before[2].style.transform, undefined);

		for (const index of [0, 1, 102, 103]) {
			assert.equal(before[index].style.transform, `translateY(${-offset}px)`);
		}
	}

	assert.equal(access.shift(2, 102, 105, -88), false);
	assert.equal(access.shift(2, 102, 104, Infinity), false);
	assert.deepEqual(access.root.children.map((element) => element.moves), moves);
	access.render(items);
	assert.equal(access.root.style.transform, "");
	assert.equal(before[0].style.transform, "");
	assert.equal(access.root.children[3], before[3]);
	assert.equal(access.shift(0, 104, 104, -92), true);
	assert.equal(access.shift(0, 104, 104, 0), true);
	assert.equal(access.root.style.transform, "");
});

test("同じ行に押下処理を付け外ししても、操作と読み上げの状態が古い要素に残らない", (t) => {
	const { access, actions } = setup(t);
	const text = { ...field("9", "項目9"), role: "text", value: null, pressable: false };

	access.render([text]);
	const first = access.root.children[0];

	assert.ok(!(first instanceof Button));
	access.render([{ ...text, pressable: true, live: "polite", selected: true, language: "ja" }]);
	const button = access.root.children[0];

	assert.ok(button instanceof Button);
	assert.equal(button.getAttribute("aria-live"), "polite");
	assert.equal(button.getAttribute("aria-current"), "true");
	assert.equal(button.getAttribute("lang"), "ja");
	assert.equal(first.isConnected, false);
	button.dispatchEvent(new Event("click"));
	access.render([{ ...text, pressable: true }]);
	assert.equal(access.root.children[0], button);
	assert.equal(button.getAttribute("aria-live"), null);
	assert.equal(button.getAttribute("aria-current"), null);
	assert.equal(button.getAttribute("lang"), null);

	access.render([text]);
	assert.equal(access.root.children.length, 1);
	assert.ok(!(access.root.children[0] instanceof Button));
	button.dispatchEvent(new Event("click"));
	access.root.children[0].dispatchEvent(new Event("click"));
	assert.deepEqual(actions, [[9, 0]]);
});
