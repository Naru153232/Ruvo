// Engine の代役: `__ruvo.commit` の ops をメモリ上のツリーに適用する。

export type MockNode = {
	id: number;
	tag: string;
	text: string;
	props: Record<string, string | number | boolean>;
	children: MockNode[];
	parent: MockNode | null;
};

export type MockHost = {
	root: MockNode | null;
	batches: any[][][];
	emit(id: number, type: string, payload?: unknown): unknown;
	/** 画面のツリーを短い文字列にする。 */
	dump(node?: MockNode | null): string;
	find(predicate: (node: MockNode) => boolean): MockNode;
	/** 破棄されていないノードの数。 */
	count(): number;
};

/** 代役のホストを globalThis に置く。 */
export function installMockHost(): MockHost {
	const nodes = new Map<number, MockNode>();
	const used = new Set<number>();
	let handler: ((id: number, type: string, payload: unknown) => unknown) | null = null;
	const host: MockHost = {
		root: null,
		batches: [],
		emit(id: number, type: string, payload: unknown = {}) {
			return handler?.(id, type, payload);
		},
		dump(node = host.root) {
			if (!node) {
				return "";
			}

			if (node.tag === "#text") {
				return JSON.stringify(node.text);
			}

			const props = Object.entries(node.props)
				.map(([k, v]) => ` ${k}=${v}`)
				.join("");

			return `<${node.tag}${props}>${node.children.map((c) => host.dump(c)).join("")}</${node.tag}>`;
		},
		find(predicate) {
			/** 条件に合うノードを深さ優先で探す。 */
			const walk = (n: MockNode): MockNode | undefined =>
				predicate(n) ? n : n.children.map(walk).find(Boolean);
			const found = host.root && walk(host.root);

			if (!found) {
				throw new Error("node not found");
			}

			return found;
		},
		count: () => nodes.size,
	};
	/** id のノードを返す。無ければ失敗。 */
	const get = (id: number): MockNode => {
		const node = nodes.get(id);

		if (!node) {
			throw new Error(`unknown node ${id}`);
		}

		return node;
	};
	/** 親から外す。 */
	const detach = (node: MockNode) => {
		if (node.parent) {
			node.parent.children.splice(node.parent.children.indexOf(node), 1);
		}

		node.parent = null;
	};
	/** 子孫ごと破棄する。 */
	const destroy = (node: MockNode) => {
		node.children.forEach(destroy);
		nodes.delete(node.id);
	};
	/** id の再利用を禁じてノードを作る。 */
	const create = (id: number, tag: string, text: string) => {
		if (used.has(id) || id === 0) {
			throw new Error(`id ${id} reused`);
		}

		used.add(id);
		nodes.set(id, { id, tag, text, props: {}, children: [], parent: null });
	};

	(globalThis as any).__ruvo = {
		commit(ops: any[][]) {
			host.batches.push(ops);

			for (const [op, a, b, c] of ops) {
				if (op === "create") {
					create(a, b, "");
				} else if (op === "text") {
					create(a, "#text", b);
				} else if (op === "setText") {
					get(a).text = b;
				} else if (op === "prop") {
					if (c === null) {
						delete get(a).props[b];
					} else {
						get(a).props[b] = c;
					}
				} else if (op === "insert") {
					const parent = get(a);
					const child = get(b);

					detach(child);
					const at =
						c === null ? parent.children.length : parent.children.indexOf(get(c));

					if (at < 0) {
						throw new Error(`${c} is not a child of ${a}`);
					}

					parent.children.splice(at, 0, child);
					child.parent = parent;
				} else if (op === "remove") {
					const node = get(a);

					detach(node);
					destroy(node);

					if (host.root === node) {
						host.root = null;
					}
				} else if (op === "root") {
					const node = get(a);

					// Engine と同じく、文字列は根にできず、根にした要素は親から外れる。
					if (node.tag === "#text") {
						throw new Error("a text node cannot be the root");
					}

					detach(node);
					host.root = node;
				} else if (op === "command") {
					// 描画ツリーを変えない要素向けの命令も、対象の存在を確認する。
					get(a);
				} else {
					throw new Error(`unknown op ${op}`);
				}
			}
		},
		onEvent(next: typeof handler) {
			handler = next;
		},
	};
	return host;
}
