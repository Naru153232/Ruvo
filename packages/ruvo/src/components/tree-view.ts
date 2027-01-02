// 階層を開閉して選ぶ一覧。どの OS でも Ruvo が描く。件数が多いときは VirtualList で表示する。
import { useViewport } from "ruvo/app";
import { withParts } from "ruvo/jsx-runtime";
import type { Parts } from "ruvo/jsx-runtime";
import { jsx } from "ruvo/jsx-runtime";
import type {
	Child, ClickEvent, Component, ElementHandle, ElementProps, KeyEvent, MotionEndEvent, VNode,
} from "ruvo/jsx-runtime";
import { VirtualList } from "ruvo/list";
import type { VirtualListHandle } from "ruvo/list";
import { host } from "ruvo/operation";
import { useRef, useState } from "ruvo/state";
import { useMotionEnd } from "ruvo/timer";

export type TreeNode = {
	/** 木の中で重ならない名前。 */
	id: string;
	label: string;
	icon?: Child;
	/** 指定すると開閉できる。空の配列は、中身のない開閉できる項目になる。 */
	children?: readonly TreeNode[];
};

export type TreeViewProps = ElementProps["view"] & {
	data: readonly TreeNode[];
	/** 開いている項目の `id`。省略すると部品が持つ。 */
	expanded?: readonly string[];
	/** 部品が開閉を持つときの、最初に開く項目。 */
	defaultExpanded?: readonly string[];
	onExpandedChange?: (expanded: string[]) => void;
	/** 選んでいる項目の `id`。 */
	selected?: string;
	/** 項目を押すと呼ぶ。省略すると、押すと開閉する。 */
	onSelect?: (id: string, node: TreeNode) => void;
	/** 一覧の高さ(px)。件数が多いときに使う。省略すると 400。 */
	height?: number;
} & Parts<"row" | "toggle" | "mark" | "icon" | "label">;

/** 画面に出る 1 行。 */
export type TreeRow = {
	node: TreeNode;
	depth: number;
	parent: string | null;
	open: boolean;
};

/** この行数を超えたら、見えている行だけを作る。 */
export const VIRTUAL_ROWS = 100;

/** 開いている項目だけをたどって、出す順に並べる。 */
export function visibleRows(data: readonly TreeNode[], expanded: ReadonlySet<string>): TreeRow[] {
	const rows: TreeRow[] = [];
	const walk = (nodes: readonly TreeNode[], depth: number, parent: string | null): void => {
		for (const node of nodes) {
			const open = node.children !== undefined && expanded.has(node.id);

			rows.push({ node, depth, parent, open });

			if (open) {
				walk(node.children!, depth + 1, node.id);
			}
		}
	};

	walk(data, 0, null);

	return rows;
}

/** 閉じた枝の中にあった行を、閉じた項目の直後に残して並べる。データから消えただけの行は残さない。 */
function withLeaving(
	rows: readonly TreeRow[], before: readonly TreeRow[],
): { display: readonly TreeRow[]; leaving: Set<TreeRow> } {
	const leaving = new Set<TreeRow>();

	if (before.length === 0) {
		return { display: rows, leaving };
	}

	const visible = new Map(rows.map((row) => [row.node.id, row]));
	const parents = new Map(before.map((row) => [row.node.id, row.parent]));
	/** 閉じた項目の `id` ごとの、残す行。 */
	const closed = new Map<string, TreeRow[]>();

	for (const row of before) {
		if (visible.has(row.node.id)) {
			continue;
		}

		let parent = row.parent;

		while (parent !== null && !visible.has(parent)) {
			parent = parents.get(parent) ?? null;
		}

		const branch = parent === null ? undefined : visible.get(parent);

		if (branch && !branch.open && branch.node.children !== undefined) {
			const kept = closed.get(branch.node.id) ?? [];

			kept.push(row);
			closed.set(branch.node.id, kept);
			leaving.add(row);
		}
	}

	const display = rows.flatMap((row) => [row, ...(closed.get(row.node.id) ?? [])]);

	return { display, leaving };
}

/** 階層のある一覧。上下の矢印で移り、右で開く、左で閉じるか親へ移る。 */
export const TreeView: Component<TreeViewProps> = (props) => {
	const {
		data, expanded: given, defaultExpanded = [], onExpandedChange, selected, onSelect, height,
		disabled, class: name, className, ...rest
	} = props;
	const [own, setOwn] = useState<readonly string[]>(() => defaultExpanded);
	const expanded = new Set(given ?? own);
	const rows = visibleRows(data, expanded);
	const handles = useRef(new Map<string, ElementHandle>());
	const list = useRef<VirtualListHandle<TreeRow> | null>(null);
	/** まだ作っていない行へ移るときの、移り先。 */
	const pending = useRef<string | null>(null);
	const virtual = rows.length > VIRTUAL_ROWS;
	/** 一度でも仮想化したか。戻るときに行を作り直すので、その後は行を動かさない。 */
	const virtualized = useRef(virtual);
	/** 最初の仮想化した一覧が残っている間だけ、全体を動かす。作り直した一覧は動かさない。 */
	const appearing = useRef(virtual);

	virtualized.current ||= virtual;
	appearing.current &&= virtual;

	const { reducedMotion } = useViewport();
	// 終了を通知できないホストと動きの軽減では、閉じた行をすぐに取り除く。
	const animated = !reducedMotion && host()?.hostInfo?.motionEnd === true;
	/** 直前に描いた行。仮想化した一覧では持たず、全体を保持しない。 */
	const shown = useRef<readonly TreeRow[]>([]);
	const [, setSettled] = useState(0);
	let { display, leaving } = withLeaving(rows, animated && !virtual ? shown.current : []);

	// 残す行を足すと上限を超えるときは、動かさずに取り除く。
	if (display.length > VIRTUAL_ROWS) {
		display = rows;
		leaving = new Set();
	}

	shown.current = animated && !virtual ? display : [];

	const motion = useMotionEnd(
		leaving.size > 0 ? [...leaving].map((row) => row.node.id).join("\n") : null,
		0,
		() => {
			shown.current = rows;
			setSettled((count) => count + 1);
		},
	);
	const token = motion["data-ruvo-motion-end"];
	/** 今の依頼で、動きが終わった行。 */
	const ended = useRef({ token, ids: new Set<string>() });

	if (ended.current.token !== token) {
		ended.current = { token, ids: new Set() };
	}

	/** 残している行がすべて終わったら取り除く。親の山形の動きは待たない。 */
	const end = (id: string) => (event: MotionEndEvent): void => {
		if (event.token !== ended.current.token) {
			return;
		}

		ended.current.ids.add(id);

		if (ended.current.ids.size >= leaving.size) {
			motion.onMotionEnd?.(event);
		}
	};

	/** 開閉を切り替えて知らせる。 */
	const toggle = (id: string): void => {
		const next = new Set(expanded);

		if (!next.delete(id)) {
			next.add(id);
		}

		setOwn([...next]);
		onExpandedChange?.([...next]);
	};

	/** 指定した番号の行へフォーカスを移す。 */
	const move = (index: number): void => {
		const row = rows[Math.min(Math.max(index, 0), rows.length - 1)];

		if (!row) {
			return;
		}

		const handle = handles.current.get(row.node.id);

		if (handle) {
			handle.focus();
			return;
		}

		pending.current = row.node.id;
		list.current?.scrollToIndex({ index: rows.indexOf(row), viewPosition: 0.5 });
	};

	/** 矢印キーの操作。 */
	const onKey = (row: TreeRow, index: number) => (event: KeyEvent): void => {
		const { node, open } = row;
		const branch = node.children !== undefined;
		const actions: Record<string, () => void> = {
			ArrowUp: () => move(index - 1),
			ArrowDown: () => move(index + 1),
			Home: () => move(0),
			End: () => move(rows.length - 1),
			ArrowRight: () => {
				if (branch && !open) {
					toggle(node.id);
				} else if (open && node.children!.length > 0) {
					move(index + 1);
				}
			},
			ArrowLeft: () => {
				if (open) {
					toggle(node.id);
				} else if (row.parent !== null) {
					move(rows.findIndex((other) => other.node.id === row.parent));
				}
			},
		};
		const action = actions[event.key];

		if (action) {
			event.preventDefault();
			event.stopPropagation();
			action();
		}
	};

	/** 行を作る。`closing` は閉じた枝に残している行で、操作も読み上げも受けない。 */
	const item = (row: TreeRow, index: number, closing = false): VNode => {
		const { node, depth, open } = row;
		const branch = node.children !== undefined;
		const checked = selected === node.id;

		return jsx("view", {
			class: [
				"ruvo-tree-row",
				!virtualized.current && !closing && "ruvo-tree-enter",
				checked && "ruvo-checked",
				closing && "ruvo-leaving",
			].filter(Boolean).join(" "),
			style: { "padding-left": `${8 + depth * 20}px` },
			role: "treeitem",
			"aria-label": node.label,
			"aria-level": depth + 1,
			"aria-expanded": branch ? open : undefined,
			"aria-selected": selected === undefined ? undefined : checked,
			disabled,
			...(closing && {
				"aria-hidden": true,
				pointerEvents: "none" as const,
				tabIndex: -1,
				"data-ruvo-motion-end": token,
				onMotionEnd: token === undefined ? undefined : end(node.id),
			}),
			ref: (element: ElementHandle | null) => {
				if (!element) {
					handles.current.delete(node.id);
					return;
				}

				handles.current.set(node.id, element);

				if (!closing && pending.current === node.id) {
					pending.current = null;
					element.focus();
				}
			},
			onKeyDown: closing ? undefined : onKey(row, index),
			onPress: closing
				? undefined
				: () => {
					if (onSelect) {
						onSelect(node.id, node);
					} else if (branch) {
						toggle(node.id);
					}
				},
			children: [
				jsx("view", {
					class: "ruvo-tree-toggle",
					"aria-hidden": true,
					onPress: branch && !closing
						? (event: ClickEvent) => {
							event.stopPropagation();
							toggle(node.id);
						}
						: undefined,
					children: branch
						? jsx("view", {
							class: open ? "ruvo-tree-mark ruvo-checked" : "ruvo-tree-mark",
						})
						: null,
				}),
				node.icon === undefined
					? null
					: jsx("view", {
						class: "ruvo-tree-icon",
						children: typeof node.icon === "string"
							? jsx("text", { children: node.icon })
							: node.icon,
					}),
				jsx("text", { class: "ruvo-tree-label", numberOfLines: 1, children: node.label }),
			],
		}, node.id);
	};

	/** `onKeyDown` に渡す番号は、残している行を数えない。 */
	let position = 0;

	return jsx("view", {
		role: "tree",
		...rest,
		disabled,
		class: ["ruvo-tree", appearing.current && "ruvo-tree-appear", className ?? name]
			.filter(Boolean)
			.join(" "),
		children: virtual
			? jsx(VirtualList<TreeRow>, {
				ref: list,
				data: rows,
				// 省略時の高さは Engine の default.css にあり、アプリの CSS で変えられる。
				height,
				estimatedItemSize: 36,
				keyExtractor: (row: TreeRow) => row.node.id,
				renderItem: (row: TreeRow, index: number) => item(row, index),
			})
			: display.map((row) => leaving.has(row) ? item(row, -1, true) : item(row, position++)),
	});
};

withParts(TreeView, {
	row: "ruvo-tree-row",
	toggle: "ruvo-tree-toggle",
	mark: "ruvo-tree-mark",
	icon: "ruvo-tree-icon",
	label: "ruvo-tree-label",
});
