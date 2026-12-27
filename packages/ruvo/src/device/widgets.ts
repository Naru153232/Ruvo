// ホーム画面などのウィジェットを登録し、文字と色だけの要素を送る。
import { Fragment, Suspended } from "ruvo/jsx-runtime";
import type { Child, Component, VNode } from "ruvo/jsx-runtime";
import { DeviceError, byteLength, host, submit, task } from "ruvo/operation";
import type { DeviceTask } from "ruvo/operation";
import { diffProps } from "ruvo/props";
import { runAll, untracked } from "ruvo/reactive";
import type { Scope } from "ruvo/reactive";
import type { Hooks, Pass, Phases } from "ruvo/runtime";
import { effect, runComponent } from "ruvo/state";

const MAX_BYTES = 64 * 1024;

/** 評価をまたいで残す、部品1つ分の状態。 */
type Mounted = { type: unknown; hooks: Hooks; scope: Scope };

/** 部品の木の中での場所と、その部品。 */
type Tree = Map<string, Mounted>;

/** 要素を作る命令と、この依頼の中だけで使う番号。 */
type Snapshot = {
	ops: unknown[][];
	nextId: number;
	/** 前の評価と今の評価の部品。 */
	before: Tree;
	after: Tree;
	/** 中身が決まった後に行う処理。 */
	phases: Phases;
};

/** 空の記録を作る。`before` を渡すと、同じ場所の部品の state と effect を引き継ぐ。 */
function createSnapshot(before: Tree = new Map()): Snapshot {
	const phases: Phases = { detach: [], attach: [], cleanups: [], effects: [] };

	return { ops: [], nextId: 1, before, after: new Map(), phases };
}

/** 部品を呼び出して中身の番号を集める。画面の状態や描画には触れない。 */
function append(snapshot: Snapshot, child: Child, scope: Scope | null, place: string): number[] {
	if (child === null || child === undefined || typeof child === "boolean") {
		return [];
	}

	if (Array.isArray(child)) {
		return child.flatMap((item, index) => {
			// キーがあれば、並べ替えても同じ部品の state を使う。
			const key = typeof item === "object" && item !== null && "key" in item ? item.key : null;
			const name = key === null || key === undefined ? index : `${typeof key}:${key}`;

			return append(snapshot, item, scope, `${place}/${name}`);
		});
	}

	if (typeof child !== "object") {
		const id = snapshot.nextId++;

		snapshot.ops.push(["text", id, String(child)]);
		return [id];
	}

	if ((child.type as unknown) === Fragment) {
		return append(snapshot, child.props.children, scope, `${place}/f`);
	}

	if (typeof child.type === "function") {
		return appendComponent(snapshot, child, scope, place);
	}

	return [appendElement(snapshot, child, scope, place)];
}

/** 部品を呼び出す。同じ場所に同じ部品があれば、前の state と effect を使う。 */
function appendComponent(
	snapshot: Snapshot, node: VNode, parent: Scope | null, place: string,
): number[] {
	const here = `${place}/c`;
	const found = snapshot.before.get(here);
	const previous = found?.type === node.type ? found : undefined;
	// Provider の値を子孫が読めるよう、部品ごとに範囲を作る。
	const scope: Scope = previous?.scope ?? { parent, dependencies: new Map() };
	const work: Array<[keyof Phases, () => void]> = [];
	const component = node.type as unknown as Component<any>;
	const { rendered, hooks } = runComponent(
		component, node.props, previous?.hooks ?? new Map(), false, work, scope,
	);

	snapshot.after.set(here, { type: node.type, hooks, scope });
	const ids = append(snapshot, rendered, scope, here);

	// 画面と同じく、子の effect の後に親の effect を実行する。
	for (const [phase, run] of work) {
		snapshot.phases[phase].push(run);
	}

	return ids;
}

/** 組み込みの要素を作り、属性と子を加える。 */
function appendElement(
	snapshot: Snapshot, node: VNode, scope: Scope | null, place: string,
): number {
	const id = snapshot.nextId++;

	snapshot.ops.push(["create", id, node.type]);
	// 普段の画面と同じ変換を使う。ここで使われるのは命令の配列だけ。
	diffProps({ ops: snapshot.ops } as unknown as Pass, id, {}, node.props);

	for (const child of append(snapshot, node.props.children, scope, `${place}/${node.type}`)) {
		snapshot.ops.push(["insert", id, child, null]);
	}

	return id;
}

/** 中身を、Engine に渡す文字列にする。 */
function encode(snapshot: Snapshot, content: Child): string {
	const roots = append(snapshot, content, null, "");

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
		return send(name, () => encode(createSnapshot(), content));
	},
};

/** ビルドのときに OS へ登録するので、`name`、`title`、`size` は固定の文字列で書く。 */
export type WidgetOptions = {
	/** 英小文字で始まる 40 文字以内の英小文字、数字、ハイフン。公開後は変えない。 */
	name: string;
	/** ウィジェットを選ぶ画面に出る名前。60 文字まで。 */
	title: string;
	/** 最初の大きさ。既定は `small`。 */
	size?: "small" | "medium" | "large";
	/** 表示する部品。一番外側の要素は1つにする。 */
	content: Component;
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

/** なくなった部品と入れ替わった部品の、effect の後片付けを予約する。 */
function unmount(snapshot: Snapshot): void {
	for (const [place, { hooks }] of snapshot.before) {
		const kept = snapshot.after.get(place)?.hooks;

		for (const [name, hook] of hooks) {
			if (hook.kind === "effect" && hook.cleanup && kept?.get(name) !== hook) {
				snapshot.phases[hook.layout ? "detach" : "cleanups"].push(hook.cleanup);
			}
		}
	}
}

/** 部品を動かし続け、読んだ state が変わるたびに、違う中身だけを送る。 */
function start({ name, content }: WidgetOptions): void {
	let mounted: Tree = new Map();
	let sent: string | undefined;

	effect(() => {
		const snapshot = createSnapshot(mounted);
		let input: string;

		try {
			input = encode(snapshot, { type: content as never, props: {}, key: null });
		} catch (error) {
			// 失敗した評価は捨て、前の中身と effect を残す。
			if (error instanceof Suspended) {
				error.wait();
			} else {
				report(name, error);
			}

			return;
		}

		unmount(snapshot);
		mounted = snapshot.after;

		if (input !== sent) {
			sent = input;
			waiting.set(name, input);
			void sendAll();
		}

		const { detach, attach, cleanups, effects } = snapshot.phases;
		const errors: unknown[] = [];

		// effect が読む state で、中身まで作り直さない。
		untracked(() => runAll([...detach, ...attach, ...cleanups, ...effects], errors));
		errors.forEach((error) => report(name, error));
	});
}

/**
 * ホーム画面のウィジェットを登録する。`render()` を呼ぶファイルの直下に書く。
 * 中身は画面と別に動き続ける普通の部品で、どの画面を開いていても state の変化で送り直す。
 * ウィジェットを使えない環境では、中身の部品を呼び出さない。
 */
export function registerWidget(options: WidgetOptions): void {
	// ほかのファイルの読み込みと最初の画面を先に終わらせる。
	void Promise.resolve().then(() => {
		if (Widgets.isAvailable()) {
			start(options);
		}
	});
}
