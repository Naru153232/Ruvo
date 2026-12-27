// 並べ替えと削除のできる一覧。つまみを引くか、行を長押しして動かす。キーボードと支援技術でも
// 同じ操作ができる。並びはアプリが持ち、部品は通知だけする。どの OS でも Ruvo が描く。
import { jsx } from "ruvo/jsx-runtime";
import type {
	AccessibilityActionEvent, Child, ClickEvent, ElementProps, Key, KeyEvent, LayoutEvent,
	PointerEvent, VNode,
} from "ruvo/jsx-runtime";
import { builtinLabel } from "ruvo/locale";
import { PanResponder } from "ruvo/pan-responder";
import type { PanResponderInstance } from "ruvo/pan-responder";
import { useRef, useState } from "ruvo/state";
import { SwipeActions } from "ruvo/swipe-actions";

export type ReorderableListProps<T = any> = Omit<ElementProps["view"], "children"> & {
	data: readonly T[];
	renderItem: (item: T, index: number) => Child;
	keyExtractor: (item: T, index: number) => Key;
	/** 行を動かしたら呼ぶ。`to` は動かした後の番号。 */
	onMove: (from: number, to: number) => void;
	/** 指定すると、横へ引くか Delete キーで削除できる。 */
	onDelete?: (index: number) => void;
	/** 行の名前。つまみの読み上げに使う。 */
	itemLabel?: (item: T, index: number) => string;
	ListEmptyComponent?: Child;
};

/** 動かしている行。 */
type Drag = { from: number; to: number; dy: number };

/** `from` の行を `to` へ動かした写しを返す。`onMove` で配列を作り直すときに使える。 */
export function moveItem<T>(data: readonly T[], from: number, to: number): T[] {
	const next = [...data];
	const [item] = next.splice(from, 1);

	next.splice(to, 0, item as T);

	return next;
}

/** 引いた量と各行の高さから、移り先の番号を返す。隣の行の半分を越えたら入れ替わる。 */
export function dropIndex(heights: readonly number[], from: number, dy: number): number {
	let to = from;
	let passed = 0;
	const step = dy < 0 ? -1 : 1;

	for (let index = from + step; index >= 0 && index < heights.length; index += step) {
		if (Math.abs(dy) <= passed + heights[index]! / 2) {
			break;
		}

		passed += heights[index]!;
		to = index;
	}

	return to;
}

/** 行を並べ替えられる一覧。すべての行を作るので、件数の多い一覧には向かない。 */
export function ReorderableList<T>(props: ReorderableListProps<T>): VNode {
	const {
		data, renderItem, keyExtractor, onMove, onDelete, itemLabel, ListEmptyComponent, disabled,
		class: given, className, ...rest
	} = props;
	const [drag, setDrag] = useState<Drag | null>(null);
	const heights = useRef(new Map<Key, number>());
	const keys = data.map(keyExtractor);
	const held = useRef<Drag | null>(null);
	/** 描き直しても同じ受け持ちを使い、最新の値はここから読む。 */
	const latest = useRef({ keys, onMove, disabled });
	const responders = useRef(new Map<Key, { row: PanResponderInstance; grip: PanResponderInstance }>());

	latest.current = { keys, onMove, disabled };

	/** 動かしている状態を変える。 */
	const show = (next: Drag | null): void => {
		held.current = next;
		setDrag(next);
	};

	/** 行を持ち上げる。 */
	const lift = (key: Key): void => {
		const from = latest.current.keys.indexOf(key);

		if (!latest.current.disabled && from >= 0) {
			show({ from, to: from, dy: 0 });
		}
	};

	/** 指を離したら、動いていれば知らせる。 */
	const drop = (): void => {
		const now = held.current;

		if (now) {
			show(null);

			if (now.from !== now.to) {
				latest.current.onMove(now.from, now.to);
			}
		}
	};

	/** 持ち上げた行を指に合わせて動かす。 */
	const follow = (dy: number): void => {
		const now = held.current;

		if (now) {
			const sizes = latest.current.keys.map((key) => heights.current.get(key) ?? 44);

			show({ from: now.from, dy, to: dropIndex(sizes, now.from, dy) });
		}
	};

	/** 行と、そのつまみの指の操作。 */
	const respond = (key: Key) => {
		let found = responders.current.get(key);

		if (!found) {
			const shared = {
				onPanResponderMove: (_: unknown, { dy }: { dy: number }) => follow(dy),
				onPanResponderRelease: drop,
				onPanResponderTerminate: () => show(null),
				onPanResponderTerminationRequest: () => false,
			};

			found = {
				// 行は、長押しで持ち上げた後の動きだけを受け持ち、それまではスクロールに任せる。
				row: PanResponder.create({
					...shared,
					onMoveShouldSetPanResponderCapture: () => held.current !== null,
				}),
				grip: PanResponder.create({
					...shared,
					onStartShouldSetPanResponder: () => !latest.current.disabled,
					onPanResponderGrant: () => lift(key),
				}),
			};
			responders.current.set(key, found);
		}

		return found;
	};

	/** 動かしている間の、行のずらし方。 */
	const shift = (index: number): number => {
		if (!drag) {
			return 0;
		}

		if (index === drag.from) {
			return drag.dy;
		}

		const height = heights.current.get(keys[drag.from]!) ?? 44;

		if (index > drag.from && index <= drag.to) {
			return -height;
		}

		return index < drag.from && index >= drag.to ? height : 0;
	};

	/** 上下へ 1 つ動かす。 */
	const step = (index: number, by: -1 | 1): void => {
		const to = index + by;

		if (!disabled && to >= 0 && to < data.length) {
			onMove(index, to);
		}
	};

	/** 1 行を作る。 */
	const row = (item: T, index: number): VNode => {
		const key = keys[index]!;
		const pan = respond(key);
		const name = itemLabel?.(item, index);
		const actions = [
			{ name: "ruvo-up", label: builtinLabel("moveUp") },
			{ name: "ruvo-down", label: builtinLabel("moveDown") },
			...(onDelete ? [{ name: "ruvo-delete", label: builtinLabel("delete") }] : []),
		];
		const body = jsx("view", {
			class: "ruvo-reorder-body",
			children: [
				jsx("view", { class: "ruvo-reorder-content", children: renderItem(item, index) }),
				jsx("view", {
					...pan.grip.panHandlers,
					class: "ruvo-reorder-grip",
					role: "button",
					"aria-label": name ? `${builtinLabel("reorder")}: ${name}` : builtinLabel("reorder"),
					disabled,
					accessibilityActions: actions,
					onAccessibilityAction: (event: AccessibilityActionEvent) => {
						const action = event.nativeEvent.actionName;

						if (action === "ruvo-delete") {
							onDelete?.(index);
						} else {
							step(index, action === "ruvo-up" ? -1 : 1);
						}
					},
					onKeyDown: (event: KeyEvent) => {
						if (event.key === "ArrowUp" || event.key === "ArrowDown") {
							event.preventDefault();
							event.stopPropagation();
							step(index, event.key === "ArrowUp" ? -1 : 1);
						} else if (onDelete && (event.key === "Delete" || event.key === "Backspace")) {
							event.preventDefault();
							event.stopPropagation();
							onDelete(index);
						}
					},
					children: [0, 1, 2].map((line) => jsx("view", { class: "ruvo-reorder-line" }, line)),
				}),
			],
		});

		return jsx("view", {
			...pan.row.panHandlers,
			class: drag?.from === index ? "ruvo-reorder-row ruvo-reorder-lifted" : "ruvo-reorder-row",
			style: drag ? { transform: `translateY(${shift(index)}px)` } : undefined,
			onLayout: (event: LayoutEvent) => heights.current.set(key, event.height),
			onLongPress: (event: ClickEvent) => {
				event.preventDefault();
				lift(key);
			},
			// 長押しの後、動かさずに離したとき。
			onPointerUp: (_: PointerEvent) => drop(),
			onPointerCancel: (_: PointerEvent) => show(null),
			children: onDelete
				? jsx(SwipeActions, {
					disabled,
					trailing: [{
						label: builtinLabel("delete"), destructive: true, onPress: () => onDelete(index),
					}],
					children: body,
				})
				: body,
		}, key);
	};

	return jsx("view", {
		role: "list",
		...rest,
		disabled,
		class: ["ruvo-reorder", className ?? given].filter(Boolean).join(" "),
		children: data.length === 0 ? ListEmptyComponent : data.map(row),
	});
}
