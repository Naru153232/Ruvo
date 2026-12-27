/**
 * createContext と追加したフック、入力欄の onChange が SDK で動くかを調べる。
 */
import assert from "node:assert/strict";
import { jsx } from "../packages/ruvo/src/jsx-runtime.ts";
import { Input, render } from "../packages/ruvo/src/core/core.ts";
import { createContext, useContext, useMemo, useState } from "../packages/ruvo/src/core/state.ts";

const ops: unknown[][] = [];
let dispatch: (id: number, type: string, payload: unknown) => unknown = () => undefined;

(globalThis as any).__ruvo = {
	commit: (next: unknown[][]) => ops.push(...next),
	onEvent: (handler: typeof dispatch) => void (dispatch = handler),
};

const Name = createContext("なし");
let computed = 0;

/** Provider の値を読む。props がないので、値の変化だけで描き直される。 */
function Reader() {
	const name = useContext(Name);
	const label = useMemo(() => `${name}:${++computed}`, [name]);

	return jsx("text", { children: label });
}

const reader = jsx(Reader, {});

/** 入力欄の値を配る。 */
function App() {
	const [name, setName] = useState("a");
	const input = jsx(Input, { value: name, onChange: (event: { value: string }) => setName(event.value) });

	return jsx("view", { children: [input, jsx(Name.Provider, { value: name, children: reader })] });
}

render(jsx(App, {}));

const inputId = ops.find((op) => op[0] === "create" && op[2] === "input")![1] as number;

assert.ok(ops.some((op) => op[0] === "text" && op[2] === "a:1"));
ops.length = 0;
dispatch(inputId, "input", { value: "b" });
assert.ok(ops.some((op) => op[0] === "setText" && op[2] === "b:2"));
console.log("context と onChange を確認しました");
