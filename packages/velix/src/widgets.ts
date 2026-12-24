// ホーム画面などのウィジェットに、文字と色だけの要素を送る。
import { Fragment } from "velix/jsx-runtime";
import type { Child, VNode } from "velix/jsx-runtime";
import { DeviceError, byteLength, host, submit, task } from "velix/operation";
import type { DeviceTask } from "velix/operation";
import { diffProps } from "velix/props";
import type { Pass } from "velix/runtime";
import type { Scope } from "velix/reactive";
import { runComponent } from "velix/state";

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

export const Widgets = {
	/** このアプリがウィジェットを持ち、端末も対応しているか。開発版では false。 */
	isAvailable(): boolean {
		return !!host()?.hostInfo?.widgets;
	},
	/**
	 * 設定ファイルの名前を指定して中身を差し替える。アプリを閉じても最後の中身が残る。
	 * 使えるのは View と Text、それらを組み合わせた部品。押すとアプリが開く。
	 */
	update(name: string, content: Child): DeviceTask<void> {
		return task<void>((finish, fail) => {
			const engine = host();

			if (!engine?.hostInfo?.widgets) {
				throw new DeviceError("unavailable");
			}

			const snapshot: Snapshot = { ops: [], nextId: 1 };
			const roots = append(snapshot, content);

			if (typeof name !== "string" || roots.length !== 1) {
				throw new DeviceError("invalid");
			}

			const input = JSON.stringify({ root: roots[0], ops: snapshot.ops });

			if (byteLength(input, MAX_BYTES) > MAX_BYTES) {
				throw new DeviceError("too_large");
			}

			return submit(engine, "widget", ["update", name, input], { finish: () => finish(), fail });
		});
	},
};
