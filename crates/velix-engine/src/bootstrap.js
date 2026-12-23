/**
 * アプリのJSを動かすための共通の土台。Engineの起動時に1回だけ評価する。
 *
 * 主な機能
 * - モジュールの登録、読み込み、変更のあった部分だけの再評価
 * - `globalThis.__velix`(SDKが使う画面の操作)
 * - タイマー、console、エラーの位置の読み取り
 *
 * EngineとJSのやり取りは、どのJSエンジンでも使えるように文字列だけで行う。JSが残した結果は
 * ためておき、Engineが `drain` でまとめて受け取る。
 */
(() => {
	const global = globalThis;
	if (global.__velixHost) return;
	const isBrowser = typeof document !== "undefined" || typeof WorkerGlobalScope !== "undefined";

	/** Engineにまだ渡していない結果。 */
	let output = { ops: [], logs: [], errors: [] };
	/** Engineから呼ばれている最中か。 */
	let depth = 0;
	/** Engineが知らせた時刻と、そのときの `Date.now()`。 */
	let time = 0;
	let timeSetAt = Date.now();

	/** Engineの外で結果ができたら、受け取りに来るよう頼む。 */
	function notify() {
		if (depth === 0) global.__velixWake?.();
	}

	/** Engineの時刻を覚える。 */
	function setTime(now) {
		time = now;
		timeSetAt = Date.now();
	}

	/** Engineの時計での現在の時刻を返す。 */
	function currentTime() {
		return time + Math.max(0, Date.now() - timeSetAt);
	}

	/** `work` を実行し、例外を記録する。最後まで動いたかを返す。 */
	function guard(work) {
		depth++;
		try {
			work();
			return true;
		} catch (error) {
			output.errors.push(describe(error));
			return false;
		} finally {
			depth--;
			if (output.errors.length) notify();
		}
	}

	// ---- モジュール ----

	/** 読み込み済みのモジュール。`exports` が `null` なら、まだ評価していない。 */
	const modules = new Map();
	/** 受け取ったが、まだ反映していない関数。 */
	const pending = new Map();
	/** 前の更新で評価に失敗し、次の更新でもう一度評価するもの。 */
	let retry = new Set();

	/** モジュールを、まだなら評価して、公開しているものを返す。 */
	function load(id, importer) {
		importer?.deps.add(id);
		const record = modules.get(id);
		if (!record) throw new Error(`モジュールが見つかりません: ${id}`);
		if (record.exports) return record.exports;
		const exports = (record.exports = {});
		const define = (name, get) =>
			Object.defineProperty(exports, name, { enumerable: true, configurable: true, get });
		record.run.call(
			undefined,
			(next) => load(next, record),
			(getters) => Object.entries(getters).forEach(([name, get]) => define(name, get)),
			(other) => {
				for (const name of Object.keys(other)) {
					if (name !== "default" && !(name in exports)) define(name, () => other[name]);
				}
			},
			async (next) => load(next, record),
		);
		return exports;
	}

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
	 * 失敗したら、モジュールを前の状態に戻す。
	 *
	 * 失敗する前に `commit` された画面の変更は取り消さない。SDKは画面を組み立て終えてから、自分の状態の
	 * 更新と `commit` をまとめて行う。ここで取り消すと、SDKの覚えている画面とずれるため。
	 */
	function apply({ entry, removed }) {
		const before = new Map(modules);
		for (const id of removed) modules.delete(id);
		const stale = collectStale();
		for (const id of stale) {
			const run = pending.get(id) ?? modules.get(id)?.run;
			if (run) modules.set(id, { run, exports: null, deps: new Set() });
		}
		pending.clear();
		const done = guard(() => void load(entry, null));
		retry = done ? new Set() : stale;
		if (!done) {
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

	// ---- エラー ----

	/** スタックの1行から、ファイルと位置を読む。V8とQuickJSは `at`、JavaScriptCoreは `@` で書く。 */
	const FRAME = /^\s*(?:at (?:.*? \()?|[^@]*@)?(.+?):(\d+)(?::(\d+))?\)?$/;

	/** 例外を、Engineに渡す形にする。位置は、できるだけアプリのファイルを指す。 */
	function describe(error) {
		const isError = error !== null && typeof error === "object" && "message" in error;
		const message = isError ? `${error.name ?? "Error"}: ${error.message}` : String(error);
		const frames = String((isError && error.stack) || "")
			.split("\n")
			.map((line) => FRAME.exec(line))
			.filter((match) => match && modules.has(match[1]))
			.map(([, module, line, column]) => ({
				module,
				line: Number(line),
				column: column ? Number(column) : null,
			}));
		const own = frames.find((frame) => !/^velix(\/|$)/.test(frame.module));
		return { message, ...(own ?? frames[0]) };
	}

	// ---- console ----

	/** 記録用に値を文字列にする。 */
	function format(value) {
		if (typeof value === "string") return value;
		if (value instanceof Error) return describe(value).message;
		if (typeof value === "object" && value !== null) {
			try {
				return JSON.stringify(value) ?? String(value);
			} catch {
				return Object.prototype.toString.call(value);
			}
		}
		return String(value);
	}

	if (!isBrowser) {
		const log = (level) => (...values) => {
			output.logs.push([level, values.map(format).join(" ")]);
			notify();
		};
		global.console = {
			debug: log("debug"),
			log: log("info"),
			info: log("info"),
			warn: log("warn"),
			error: log("error"),
		};
	}

	// ---- タイマー ----

	/** 番号ごとのタイマー。 */
	const timers = new Map();
	let frameCallbacks = new Map();
	let nextTimer = 1;

	/** タイマーを加えて番号を返す。 */
	function addTimer(callback, delay, interval, values) {
		const wait = Math.max(interval ? 4 : 0, Number(delay) || 0);
		const id = nextTimer++;
		timers.set(id, { at: currentTime() + wait, callback, values, every: interval ? wait : null });
		return id;
	}

	/** 時刻になったタイマーを、早い順に呼ぶ。途中で加わったものは次の回に回す。 */
	function runTimers() {
		const due = [...timers].filter(([, timer]) => timer.at <= time);
		due.sort(([, a], [, b]) => a.at - b.at);
		for (const [id, timer] of due) {
			if (!timers.has(id)) continue;
			// 遅れた分をまとめて呼ばないように、次の時刻は今から数える。
			if (timer.every === null) timers.delete(id);
			else timer.at = time + timer.every;
			guard(() => timer.callback(...timer.values));
		}
	}

	const remove = (id) => void timers.delete(id);
	global.setTimeout ??= (callback, delay, ...values) => addTimer(callback, delay, false, values);
	global.setInterval ??= (callback, delay, ...values) => addTimer(callback, delay, true, values);
	global.clearTimeout ??= remove;
	global.clearInterval ??= remove;
	global.requestAnimationFrame ??= (callback) => {
		frameCallbacks.set(nextTimer, callback);
		return nextTimer++;
	};
	global.cancelAnimationFrame ??= (id) => void frameCallbacks.delete(id);
	global.queueMicrotask ??= (callback) => void Promise.resolve().then(() => guard(callback));
	global.performance ??= { now: currentTime };

	// ---- SDKとEngineのつなぎ ----

	let handler = null;
	global.__velix = {
		viewport: undefined,
		/** 画面の変更を、書かれた順にためる。 */
		commit(ops) {
			output.ops.push(...ops);
			notify();
		},
		/** イベントを受け取る関数を登録する。 */
		onEvent(next) {
			handler = next;
		},
	};

	/** Engineが呼ぶ関数。引数と戻り値は文字列。 */
	global.__velixHost = {
		/** モジュールの関数を受け取る。Engineが評価するコードから呼ばれる。 */
		define(id, run) {
			pending.set(id, run);
		},
		/** 受け取ったモジュールを反映し、成功したら `"true"` を返す。 */
		apply: (json) => String(apply(JSON.parse(json))),
		/** 次の更新で評価し直す必要があるかを返す。 */
		isStale: (json) =>
			String(pending.size > 0 || retry.size > 0 || !modules.get(JSON.parse(json))?.exports),
		/** イベントを配り、アプリが処理したら `"true"` を返す。 */
		event(json) {
			const { now, id, type, payload } = JSON.parse(json);
			setTime(now);
			if (id === 0 && type === "viewport") global.__velix.viewport = payload;
			let handled = false;
			guard(() => {
				handled = handler?.(id, type, payload) === true;
			});
			return String(handled);
		},
		/** 時刻を進め、時刻になったタイマーを動かす。 */
		tick(now) {
			setTime(Number(now));
			runTimers();
			return "";
		},
		/** 画面を描く直前の処理を動かす。 */
		frame(now) {
			setTime(Number(now));
			const callbacks = frameCallbacks;
			frameCallbacks = new Map();
			for (const callback of callbacks.values()) guard(() => callback(time));
			return "";
		},
		/** たまった結果を渡す。何もなければ空文字列を返す。 */
		drain() {
			let wake = null;
			for (const timer of timers.values()) wake = Math.min(wake ?? Infinity, timer.at);
			const result = JSON.stringify({ ...output, wake, frame: frameCallbacks.size > 0 });
			output = { ops: [], logs: [], errors: [] };
			return result;
		},
	};
})();
