// タブの部品 (Tab、BottomTab) が共有する、項目の読み取りと選択中の内容の表示。
import { message } from "ruvo/messages";
import { Fragment, jsx } from "ruvo/jsx-runtime";
import type { Child, Component, VNode } from "ruvo/jsx-runtime";
import { useState } from "ruvo/state";

/** アイコン。`import` した画像、`<Icon />` のような部品、選択の状態から作る関数のいずれか。 */
export type TabIcon = Child | ((state: { selected: boolean }) => Child);

export type TabItemOptions = {
	/** 見出し。 */
	title?: string;
	icon?: TabIcon;
	/** 選んでいる間のアイコン。省略すると `icon` を使う。 */
	selectedIcon?: TabIcon;
	/** 0 と空文字は表示しない。 */
	badge?: number | string;
	/** 押せなくする。 */
	disabled?: boolean;
	/** SF Symbols の名前。`NativeBottomTab` の iOS のタブだけが使う。 */
	systemIcon?: string;
	/** 選んでいる間の SF Symbols の名前。 */
	selectedSystemIcon?: string;
};

export type TabItemProps = TabItemOptions & {
	/** 項目を区別する値。省略すると `title`。 */
	name?: string;
	/** 属性をまとめて指定する。同じ名前の属性より優先する。 */
	options?: TabItemOptions;
	/** 選んだときに表示する部品。 */
	component?: Component<Record<string, never>>;
	/** `component` の代わりに、表示する内容を直接書く。 */
	children?: Child;
};

export type TabEntry = TabItemOptions & {
	name: string;
	component?: Component<Record<string, never>>;
	content?: Child;
};

export type TabSelectionProps = {
	/** 選んでいる項目の `name`。指定すると自分で切り替える。 */
	value?: string;
	/** 最初に選ぶ項目の `name`。省略すると最初の項目。 */
	defaultValue?: string;
	onChange?: (value: string) => void;
};

/** 100 以上は省略して表示する。 */
export function badgeText(badge: number | string | undefined): string {
	if (typeof badge === "number") {
		return badge > 99 ? "99+" : badge > 0 ? String(badge) : "";
	}

	return badge ?? "";
}

/** 文字列は画像として、ほかは部品としてアイコンを作る。 */
export function iconView(icon: TabIcon, selected: boolean, name: string): Child {
	const source = typeof icon === "function" ? icon({ selected }) : icon;

	if (!source) {
		return null;
	}

	if (typeof source === "string") {
		return jsx("image", { class: name, src: source, "aria-hidden": true });
	}

	return jsx("view", { class: name, "aria-hidden": true, children: source });
}

/** 子を、項目とそのほかに分ける。 */
export function collectTabs(children: Child, item: Component<TabItemProps>): { entries: TabEntry[]; rest: Child[] } {
	const entries: TabEntry[] = [];
	const rest: Child[] = [];
	const visit = (child: Child): void => {
		if (Array.isArray(child)) {
			child.forEach(visit);
			return;
		}

		if (child === null || child === undefined || typeof child === "boolean") {
			return;
		}

		const node = typeof child === "object" ? (child as VNode) : undefined;

		if (node?.type === Fragment) {
			visit(node.props.children as Child);
			return;
		}

		if (node?.type !== item) {
			rest.push(child);
			return;
		}

		const { options, name, component, children: content, ...given } = node.props as TabItemProps;
		const merged = { ...given, ...options };
		const id = name ?? merged.title;

		if (id === undefined) {
			throw new Error(message("tabs.name"));
		}

		entries.push({ ...merged, name: id, component, content });
	};

	visit(children);

	return { entries, rest };
}

/** 選んでいる項目の `name` と、切り替える処理を作る。 */
export function useTabSelection(
	entries: readonly TabEntry[], props: TabSelectionProps,
): { selected: string; select: (next: string) => void } {
	const [inner, setInner] = useState<string | undefined>(() => props.defaultValue);
	const wanted = props.value ?? inner;
	const selected = entries.some((entry) => entry.name === wanted) ? wanted! : (entries[0]?.name ?? "");
	const select = (next: string): void => {
		setInner(next);

		if (next !== selected) {
			props.onChange?.(next);
		}
	};

	return { selected, select };
}

/** 項目の内容。開いたことのある内容は隠して残し、状態を保つ。 */
export function useTabPanes(entries: readonly TabEntry[], selected: string): Child {
	const [visited] = useState<Set<string>>(() => new Set());

	visited.add(selected);

	return entries.filter((entry) => visited.has(entry.name)).map((entry) =>
		jsx("view", {
			class: "ruvo-tab-pane",
			role: "tabpanel",
			style: entry.name === selected ? undefined : { display: "none" },
			children: entry.component ? jsx(entry.component, {}) : entry.content,
		}, entry.name),
	);
}
