// ホーム画面などのウィジェットに、文字と色だけの要素を送る。
import { Fragment, Suspended } from "ruvo/jsx-runtime";
import type { Child, Component, VNode } from "ruvo/jsx-runtime";
import { DeviceError, byteLength, host, submit, task } from "ruvo/operation";
import type { DeviceTask } from "ruvo/operation";
import { diffProps } from "ruvo/props";
import type { Pass } from "ruvo/runtime";
import type { Scope } from "ruvo/reactive";
import { renderingScope, runComponent, useEffect } from "ruvo/state";

const MAX_BYTES = 64 * 1024;

/** 要素を作る命令と、この依頼の中だけで使う番号。 */
type Snapshot = { ops: unknown[][]; nextId: number };

/** 子を配列にする。 */
function toList(child: Child): Child[] {
	return Array.isArray(child) ? child : [child];
}

/** 部品を呼び出して中身の番号を集める。画面の状態や描画には触れない。 */
function append(snapshot: Snapshot, child: Child, scope: Scope | null = null): number[] {
	if (child === null || child === undefined || typeof child === "boolean") {
		return [];
	}

	if (Array.isArray(child)) {
		return child.flatMap((item) => append(snapshot, item, scope));
	}

	if (typeof child === "string" || typeof child === "number") {
		const id = snapshot.nextId++;

		snapshot.ops.push(["text", id, String(child)]);
		return [id];
	}

	if ((child.type as unknown) === Fragment) {
		return append(snapshot, child.props.children, scope);
	}

	if (typeof child.type === "function") {
		// Provider の値を子孫が読めるよう、部品ごとに範囲を作る。
		const inner: Scope = { parent: scope, dependencies: new Map() };

		// useEffect の処理は受け取るだけで実行しない。ウィジェットには描画の後がない。
		const { rendered } = runComponent(child.type, child.props, new Map(), false, [], inner);

		return append(snapshot, rendered, inner);
	}

	return [appendElement(snapshot, child, scope)];
}

/** 組み込みの要素を作り、属性と子を加える。 */
function appendElement(snapshot: Snapshot, node: VNode, scope: Scope | null): number {
	const id = snapshot.nextId++;

	snapshot.ops.push(["create", id, node.type]);
	// 普段の画面と同じ変換を使う。ここで使われるのは命令の配列だけ。
	diffProps({ ops: snapshot.ops } as unknown as Pass, id, {}, node.props);

	for (const child of toList(node.props.children).flatMap((item) => append(snapshot, item, scope))) {
		snapshot.ops.push(["insert", id, child, null]);
	}

	return id;
}

/** 中身を、Engine に渡す文字列にする。`scope` は Provider の値を探し始める範囲。 */
function encode(content: Child, scope: Scope | null = null): string {
	const snapshot: Snapshot = { ops: [], nextId: 1 };
	const roots = append(snapshot, content, scope);

	if (roots.length !== 1) {
		throw new DeviceError("invalid");
	}

	const input = JSON.stringify({ root: roots[0], ops: snapshot.ops });

	if (byteLength(input, MAX_BYTES) > MAX_BYTES) {
		throw new DeviceError("too_large");
	}

	return input;
}

/** 組み立てた中身を保存し、置かれているものを描き直す。 */
function send(name: string, encoded: () => string): DeviceTask<void> {
	return task<void>((finish, fail) => {
		const engine = host();

		if (!engine?.hostInfo?.widgets) {
			throw new DeviceError("unavailable");
		}

		if (typeof name !== "string") {
			throw new DeviceError("invalid");
		}

		return submit(engine, "widget", ["update", name, encoded()], { finish: () => finish(), fail });
	});
}

export const Widgets = {
	/** このアプリがウィジェットを持ち、端末も対応しているか。開発版では false。 */
	isAvailable(): boolean {
		return !!host()?.hostInfo?.widgets;
	},
	/**
	 * 名前を指定して中身を差し替える。アプリを閉じても最後の中身が残る。
	 * 使えるのは View と Text、それらを組み合わせた部品。押すとアプリが開く。
	 */
	update(name: string, content: Child): DeviceTask<void> {
		return send(name, () => encode(content));
	},
};

/** ビルドのときに OS へ登録するので、`name`、`title`、`size` は固定の文字列で書く。 */
export type WidgetProps = {
	/** 英小文字で始まる 40 文字以内の英小文字、数字、ハイフン。公開後は変えない。 */
	name: string;
	/** ウィジェットを選ぶ画面に出る名前。60 文字まで。 */
	title: string;
	/** 最初の大きさ。既定は `small`。 */
	size?: "small" | "medium" | "large";
	/** 表示する中身。一番外側の要素は1つにする。 */
	children?: Child;
};

/** 画面を止めずに、ウィジェットだけの失敗を知らせる。 */
function report(name: string, error: unknown): void {
	console.error(`Widget ${name}:`, error);
}

/** まだ送っていない中身。同じ名前は新しいものだけを残す。 */
const waiting = new Map<string, string>();
let sending = false;

/** 一つずつ送る。同時に頼める数には上限があるので、ウィジェットが多くても枠を使い切らない。 */
async function sendAll(): Promise<void> {
	if (sending) {
		return;
	}

	sending = true;

	for (const [name, input] of waiting) {
		waiting.delete(name);

		try {
			await send(name, () => input);
		} catch (error) {
			report(name, error);
		}
	}

	sending = false;
}

/**
 * ホーム画面のウィジェットを定義する。App か render の一番外側に置き、画面には何も出さない。
 * 中身が読む state が変わると、アプリの画面と同じように自動で送り直す。
 */
export const Widget: Component<WidgetProps> = ({ name, children }) => {
	let input: string | null = null;

	if (Widgets.isAvailable()) {
		try {
			// 中身の部品もここで呼び出すので、読んだ state はこの部品の依存になる。
			input = encode(children, renderingScope() ?? null);
		} catch (error) {
			// 読み込みを待つ間は、前に送った中身を残す。
			if (!(error instanceof Suspended)) {
				report(name, error);
			}
		}
	}

	useEffect(() => {
		if (input !== null) {
			waiting.set(name, input);
			void sendAll();
		}
	}, [name, input]);

	return null;
};
