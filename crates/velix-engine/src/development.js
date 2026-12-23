/**
 * 開発サーバーから届く変更だけを評価する。配布用のアプリには含めない。
 */
function developmentModules(modules, load, guard) {
	/** 受け取ったが、まだ反映していない関数。 */
	const pending = new Map();
	/** 前の更新で評価に失敗し、次の更新でもう一度評価するもの。 */
	let retry = new Set();
	let retryReset = false;

	/** 変わったモジュールと、それを読み込んでいるモジュールをすべて集める。 */
	function collectStale() {
		const stale = new Set([...pending.keys(), ...retry]);
		for (let size = -1; size !== stale.size; ) {
			size = stale.size;
			for (const [id, record] of modules) {
				const affected = [...record.deps].some((dep) => stale.has(dep) || !modules.has(dep));
				if (affected) stale.add(id);
			}
		}
		return stale;
	}

	/**
	 * 受け取ったモジュールを反映する。評価し直すのは、変わったものと、それを使うものだけ。
	 * 失敗時にはモジュールを戻す。確定済みの画面は SDK の状態と一致させるため維持する。
	 */
	function apply({ entry, removed, reset }) {
		const before = new Map(modules);
		for (const id of removed) modules.delete(id);
		const stale = collectStale();
		// 未変更の依存ファイルにもトップレベルの state があるため、アプリ全体を再評価する。
		const restart = reset || retryReset;
		const runtime = restart && modules.get("velix/runtime")?.exports?.runtime;
		const previous = runtime && { tree: runtime.tree, key: runtime.rootKey, states: runtime.states };
		if (restart) {
			for (const id of modules.keys()) {
				if (!/^velix(\/|$)/.test(id)) stale.add(id);
			}
			if (runtime) {
				runtime.states = new Map();
				runtime.rootKey = runtime.nextId++;
			}
		}
		for (const id of stale) {
			const run = pending.get(id) ?? modules.get(id)?.run;
			if (run) modules.set(id, { run, exports: null, deps: new Set() });
		}
		pending.clear();
		const done = guard(() => void load(entry, null));
		retry = done ? new Set() : stale;
		retryReset = !done && restart;
		if (!done) {
			// 描画に失敗した更新では、以前の画面とその値を使い続ける。
			if (previous && previous.tree === runtime.tree) {
				runtime.states = previous.states;
				runtime.rootKey = previous.key;
			}
			for (const id of stale) {
				const record = modules.get(id);
				const old = before.get(id);
				if (!record) continue;
				const { exports, deps } = old ?? { exports: null, deps: record.deps };
				modules.set(id, { run: record.run, exports, deps });
			}
		}
		return done;
	}

	return {
		/** モジュールの関数を受け取る。Engineが評価するコードから呼ばれる。 */
		define(id, run) {
			pending.set(id, run);
		},
		/** 受け取ったモジュールを反映し、成功したら `"true"` を返す。 */
		apply: (json) => String(apply(JSON.parse(json))),
		/** 次の更新で評価し直す必要があるかを返す。 */
		isStale: (json) =>
			String(pending.size > 0 || retry.size > 0 || !modules.get(JSON.parse(json))?.exports),
	};
}
