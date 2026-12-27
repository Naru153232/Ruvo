// ruvo/router の公開 API。アプリ内の画面履歴を通常の SDK ツリーへ変換する。
import { message } from "ruvo/messages";
import { onAppEvent } from "ruvo/app";
import { jsx } from "ruvo/jsx-runtime";
import type { Child, KeyEvent, VNode } from "ruvo/jsx-runtime";
import { untracked } from "ruvo/reactive";
import { state, useEffect, useLayoutEffect, useRef, useState } from "ruvo/state";
import { clock } from "ruvo/timer";
import { runtime } from "ruvo/runtime";
import type { State } from "ruvo/runtime";
import { connectHistory, initialPage } from "ruvo/history";
import type { HistorySync } from "ruvo/history";
import {
	back, isFull, modalSteps, navigate, restore, snapshot, stack, start, top,
} from "ruvo/navigation";
import type { Action, Entry, Navigation, NavigationSnapshot } from "ruvo/navigation";
import { forgetHistory, keepHistory } from "ruvo/restore";
import type { Keeper } from "ruvo/restore";
import { definitions, formatPath, linkPath, match } from "ruvo/routes";
import type { ArgumentsFor, Definition, Match, Path, ScreenAnimation } from "ruvo/routes";

export { Screen } from "ruvo/routes";
export type { Route, RouteParams, ScreenAnimation } from "ruvo/routes";
export type { NavigationSnapshot } from "ruvo/navigation";

export type RouterProps = {
	children: Child;
	initialPath?: string;
	history?: boolean;
	linkPrefixes?: readonly string[];
	animation?: ScreenAnimation;
	/** 画面の出入りにかける時間(ミリ秒)。`Screen` の指定が優先する。 */
	animationDuration?: number;
	className?: string;
	onChange?: (snapshot: NavigationSnapshot) => void;
};

type Session = {
	nav: State<Navigation>;
	routes: Definition[];
	prefixes: readonly string[];
	web?: HistorySync;
	keeper?: Keeper;
	/** 一度でも表示したか。後から保存を有効にした場合は、以前の記録を読み戻さない。 */
	started?: boolean;
	/** 最後にリンクで開いた画面。続けて届いたリンクは、この画面を置き換える。 */
	linked?: number;
};
/** 表示中の Router。先に描かれた部品も、表示が確定した時点でパスを読み直せるようにする。 */
const active = state<Session | undefined>(undefined);

/** 下タブが持つ開始パス。表示中の下タブごとに一つ入る。 */
const tabBars = new Set<readonly string[]>();

/**
 * 下タブの開始パスを知らせる。リンクや `push` でそのパスへ移ると、画面を積まずにタブを切り替える。
 * 戻り値で解除する。`ruvo/bottom-tabs` が使う。
 */
export function declareTabs(paths: readonly string[]): () => void {
	tabBars.add(paths);
	return () => {
		tabBars.delete(paths);
	};
}

/** `path` がタブの開始パスか。 */
function isTab(path: string): boolean {
	return [...tabBars].some((paths) => paths.includes(path));
}

/** タブを選び、その最初の画面まで戻した履歴を返す。 */
function openTab(nav: Navigation, path: string): Navigation {
	const selected = navigate(nav, "select", path);

	return back(selected, stack(selected).length - 1);
}

/** マウントされていない画面に対する操作を明示的に知らせる。 */
function session(): Session {
	if (!active.value) {
		throw new Error(message("router.none"));
	}

	return active.value;
}

/** アプリ側の指定ミスは、画面を変更する前に伝える。 */
function required(routes: Definition[], path: string): Match {
	const target = match(routes, path);

	if (!target) {
		throw new RangeError(message("router.unknown"));
	}

	return target;
}

/** 履歴も画面も、同じ操作の結果を反映する。 */
function move(action: Action, path: string, params?: Readonly<Record<string, string>>): void {
	untracked(() => {
		const owner = session();
		const target = required(owner.routes, formatPath(path, params));

		if (owner.web?.defer(() => move(action, target.path))) {
			return;
		}

		const before = owner.nav.value;
		const toTab = (action === "push" || action === "replace") && isTab(target.path);
		const next = toTab ? openTab(before, target.path) : navigate(before, action, target.path);

		if (before === next) {
			return;
		}

		const mode = action === "select" || toTab ? "reset" : action === "replace" ? "replace" : "push";

		owner.web?.write(next, mode);
		owner.nav.value = next;
	});
}

/**
 * ブラウザに対応する履歴がなければ、アプリの画面だけを戻す。
 * 戻る数は、順番待ちの後でも正しくなるよう、実行するときの履歴から求める。
 */
function goBack(owner: Session, count: (nav: Navigation) => number): boolean {
	return untracked(() => stepBack(owner, count));
}

/** `goBack` の本体。 */
function stepBack(owner: Session, count: (nav: Navigation) => number): boolean {
	if (owner.web?.defer(() => goBack(owner, count))) {
		return true;
	}

	const before = owner.nav.value;
	const steps = count(before);
	const next = back(before, steps);

	if (before === next) {
		return false;
	}

	if (!owner.web?.back(steps)) {
		owner.web?.write(next, "reset");
		owner.nav.value = next;
	}

	return true;
}

/** 画面のイベントやアプリ側のリンク処理から利用する操作。 */
export const router = {
	/** 符号化済みの現在のパス。マウントされていなければ未定義。 */
	get current(): string | undefined {
		return active.value && top(active.value.nav.value).path;
	},
	/** 表示中のタブの開始パス。マウントされていなければ未定義。 */
	get tab(): string | undefined {
		const nav = active.value?.nav.value;

		return nav && nav.tabs[nav.selected].name;
	},
	/** 現在のタブに戻れる画面があるかを返す。 */
	get canGoBack(): boolean {
		return !!active.value && stack(active.value.nav.value).length > 1;
	},
	/** 呼び出し元の画面を残して進む。 */
	push<const P extends Path>(path: P, ...args: ArgumentsFor<P>): void {
		move("push", path, args[0]);
	},
	/** 現在の画面を破棄し、同じ位置に新しい画面を置く。 */
	replace<const P extends Path>(path: P, ...args: ArgumentsFor<P>): void {
		move("replace", path, args[0]);
	},
	/** 現在のタブから一つ戻る。先頭であれば false。 */
	back(): boolean {
		return untracked(() => !!active.value && goBack(active.value, () => 1));
	},
	/** 現在のタブを最初の画面まで戻す。すでに最初の画面なら false。 */
	popToTop(): boolean {
		return untracked(() => {
			const owner = active.value;

			return !!owner && goBack(owner, (nav) => stack(nav).length - 1);
		});
	},
	/** 指定した開始パスを持つタブを選ぶ。初回だけタブを作る。 */
	select<const P extends Path>(path: P, ...args: ArgumentsFor<P>): void {
		move("select", path, args[0]);
	},
	/** 全画面のモーダルを開く。 */
	present<const P extends Path>(path: P, ...args: ArgumentsFor<P>): void {
		move("present", path, args[0]);
	},
	/** 一番手前のモーダルを閉じる。その中で開いた画面も閉じる。 */
	dismiss(): boolean {
		return untracked(() => !!active.value && goBack(active.value, modalSteps));
	},
	/** 外部から渡されたリンクを検証し、対応する画面だけを開く。 */
	open(url: string): boolean {
		const owner = untracked(() => active.value);

		if (!owner) {
			return false;
		}

		const path = linkPath(url, owner.prefixes);
		const target = path && match(owner.routes, path);

		if (!target) {
			return false;
		}

		move("push", target.path);
		return true;
	},
	/** JSON にできる移動履歴を取り出す。 */
	snapshot(): NavigationSnapshot {
		return snapshot(session().nav.value);
	},
	/** 保存した全履歴を検証してから入れ替える。拒否した場合は現在の画面を維持する。 */
	restore(value: unknown): boolean {
		return untracked(() => {
			if (!active.value) {
				return false;
			}

			const next = restore(value, active.value.routes, active.value.nav.value);

			if (!next) {
				return false;
			}

			if (active.value.web?.defer(() => router.restore(value))) {
				return true;
			}

			active.value.web?.write(next, "reset");
			active.value.nav.value = next;
			return true;
		});
	},
};

/** OS の戻るキーとモーダルを閉じる Escape は、操作できたときだけ消費する。 */
function handleKey(event: KeyEvent): void {
	if (event.repeat) {
		return;
	}

	if ((event.key === "GoBack" && router.back()) || (event.key === "Escape" && router.dismiss())) {
		event.preventDefault();
	}
}

/**
 * OS が渡したリンクを開く。ほかのアプリも送れるので、許可した接頭辞のない値は使わない。
 * 同じ画面を表示中なら、重ねて追加しない。リンクだけで画面を増やし続けられないよう、
 * リンクで開いた画面が手前にある間と、画面数が上限のときは、手前の画面を置き換える。
 */
function receiveLink(owner: Session): boolean {
	const url = runtime.link;

	runtime.link = undefined;

	if (typeof url !== "string" || /^[/#]/.test(url)) {
		return false;
	}

	const path = linkPath(url, owner.prefixes);
	const target = path && match(owner.routes, path);

	if (!target) {
		return false;
	}

	owner.keeper?.skip();

	if (!owner.web?.defer(() => showLink(owner, target.path))) {
		showLink(owner, target.path);
	}

	return true;
}

/** リンクの画面を、表示中の画面に合わせて追加するか置き換える。 */
function showLink(owner: Session, path: string): void {
	const nav = owner.nav.value;
	const shown = top(nav);

	if (shown.path !== path) {
		move(shown.key === owner.linked || isFull(nav) ? "replace" : "push", path);
		// タブの画面は、次のリンクで置き換えない。
		owner.linked = isTab(path) ? undefined : top(owner.nav.value).key;
	}
}

/** default.css に出入りの動きがある名前。 */
const PRESETS = new Set([
	"fade", "fade_from_bottom", "slide_from_right", "slide_from_left",
	"slide_from_top", "slide_from_bottom", "zoom",
]);

/** 画面に使う動きの指定。`Screen` の指定が `Router` より優先する。 */
function motionOf(route: Match, props: RouterProps): { name: string; duration?: number } {
	const { definition } = route;

	return {
		name: definition.animation ?? props.animation ?? "default",
		duration: definition.animationDuration ?? props.animationDuration,
	};
}

/** 新しく積んだ画面に付けるクラス。CSS の指定は、既定のクラスの上から style で重ねる。 */
function enterClass(name: string): string {
	if (name === "none") {
		return "";
	}

	return PRESETS.has(name) ? `ruvo-screen-${name}` : "ruvo-screen-push";
}

/**
 * 戻るときに、取り除く画面を残して見せる時間(ミリ秒)。0 ならすぐに消す。
 * アプリの CSS の指定は逆向きの動きが分からないので、残さない。
 */
function exitTime(item: Entry, route: Match, props: RouterProps): number {
	const { name, duration } = motionOf(route, props);

	if (name === "default") {
		// default.css の長さと合わせる。
		return duration ?? (item.modal ? 300 : 250);
	}

	return PRESETS.has(name) ? duration ?? 250 : 0;
}

/**
 * 非表示の画面は key と内部状態を保ち、描画・入力・読み上げから外す。
 * `leaving` は戻る途中の画面で、操作と読み上げを受けずに手前で消えていく。
 */
function screen(
	item: Entry, route: Match, visible: boolean, canGoBack: boolean, props: RouterProps,
	motion: string, leaving = false,
): VNode {
	const { definition, path, params, query } = route;
	const { name, duration } = motionOf(route, props);
	const custom = name !== "default" && name !== "none" && !PRESETS.has(name);
	const child = jsx(definition.component, {
		path, pattern: definition.pattern, params, query, active: visible,
	});
	const classes = [
		"ruvo-screen",
		item.modal ? "ruvo-modal" : "",
		motion,
		leaving ? "ruvo-leaving" : "",
	];

	return jsx("view", {
		className: classes.filter(Boolean).join(" "),
		"aria-hidden": visible ? undefined : true,
		// 戻れる画面だけをホストに知らせる。操作中の遷移は画面のノード番号で区別する。
		ruvoBack: visible && canGoBack ? true : undefined,
		style: {
			display: visible || leaving ? "flex" : "none",
			width: "100%",
			height: "100%",
			animation: visible && custom ? name : undefined,
			animationDuration: duration !== undefined && (motion || custom) ? `${duration}ms` : undefined,
		},
		children: child,
	}, item.key);
}

/** 表示が確定した後にだけ、外部からの操作とブラウザの履歴を結び付ける。 */
function bind(owner: Session, history: boolean): () => void {
	if (active.value && active.value !== owner) {
		throw new Error(message("router.single"));
	}

	active.value = owner;
	const unbindKey = onAppEvent("keydown", handleKey);
	const unbindLink = onAppEvent("link", (event) => {
		if (receiveLink(owner)) {
			event.preventDefault();
		}
	});

	if (history) {
		owner.web = connectHistory(
			() => owner.routes,
			() => owner.nav.value,
			(nav) => { owner.nav.value = nav; },
		);
		const initial = owner.nav.value;

		// 途中から有効にした場合は、いまの画面から保存を始める。
		if (owner.started) {
			runtime.historyRead = true;
		}

		// 読み取りを待つ間に利用者が移動していれば、その画面を保つ。
		owner.keeper = keepHistory((value) => {
			if (active.value === owner && owner.nav.value === initial) {
				router.restore(value);
			}
		});
	} else if (owner.started) {
		// ログアウトなどで保存を止めたときは、前の利用者の履歴も残さない。
		forgetHistory();
	}

	owner.started = true;
	receiveLink(owner);

	return () => {
		unbindKey();
		unbindLink();
		owner.keeper?.close();
		owner.keeper = undefined;
		owner.web?.close();
		owner.web = undefined;

		if (active.value === owner) {
			active.value = undefined;
		}
	};
}

/** Screen を登録し、表示中のタブの最後の画面だけを描画する。 */
export function Router(props: RouterProps): VNode {
	const routes = definitions(props.children);
	const history = props.history !== false;
	/** 直接リンクがなければ初期画面を表示する。 */
	const first = (): Navigation => start(required(routes, props.initialPath ?? "/").path);
	const [seed] = useState(() => (history && initialPage(routes)) || first());
	const nav = state(seed);
	const [owner] = useState<Session>(() => ({ nav, routes, prefixes: [] }));
	const present = nav.value;
	const valid = present.tabs.every((tab) => match(routes, tab.name)
		&& tab.stack.every((item) => match(routes, item.path)));
	// 保存で宣言を取り除いたときだけ、使えなくなった履歴を解消する。
	const current = valid ? present : first();

	// 画面の部品の最初の useEffect からも遷移できるよう、先に結び付ける。
	useLayoutEffect(() => {
		owner.routes = routes;
		owner.prefixes = props.linkPrefixes ?? [];

		if (!valid) {
			owner.web?.write(current, "reset");
			nav.value = current;
		}
	});
	useLayoutEffect(() => bind(owner, history), [owner, history]);
	useEffect(() => {
		owner.keeper?.save(JSON.stringify(snapshot(current)));
	}, [current, history]);
	useEffect(() => {
		props.onChange?.(snapshot(current));
	}, [current]);
	const shown = top(current);
	// 画面ごとの移り変わり。新しく積んだ画面は指定の動きで、前の画面に戻るときは薄く現れる。
	const [motions] = useState(() => new Map<number, string>());
	const isFirst = motions.size === 0;
	const last = useRef(shown);
	const gone = useRef<Entry | null>(null);
	const [, setFinished] = useState(0);

	if (last.current.key !== shown.key) {
		const before = last.current;
		const route = match(routes, before.path);
		const removed = !current.tabs.some((tab) => tab.stack.some((item) => item.key === before.key));
		// 表示したことがある画面に移り、直前の画面が消えたときだけ「戻る」と扱う。
		const isBack = valid && removed && motions.has(shown.key);

		gone.current = isBack && route && exitTime(before, route, props) > 0 ? before : null;

		if (isBack && route && motionOf(route, props).name === "none") {
			motions.set(shown.key, "");
		}

		last.current = shown;
	}

	const leaving = gone.current;
	const leavingRoute = leaving ? match(routes, leaving.path) : undefined;

	useEffect(() => {
		if (!leaving || !leavingRoute) {
			return;
		}

		const timer = clock.setTimeout(() => {
			gone.current = null;
			setFinished((count) => count + 1);
		}, exitTime(leaving, leavingRoute, props));

		return () => clock.clearTimeout(timer);
	}, [leaving?.key]);

	const children = current.tabs.flatMap((tab) => tab.stack.map((item) => {
		const route = required(routes, item.path);
		const { name } = motionOf(route, props);
		const reveal = name === "none" ? "" : "ruvo-screen-reveal";

		let motion = motions.get(item.key);

		if (motion === undefined) {
			const pushed = tab.stack.length > 1;

			motion = isFirst ? "" : pushed ? enterClass(name) : reveal;
		} else if (item !== shown) {
			// 一度隠れた画面が再び現れるときは、戻る動きにする。
			motion = reveal;
		}

		motions.set(item.key, motion);

		return screen(item, route, item === shown, tab.stack.length > 1, props, motion);
	}));

	if (leaving && leavingRoute) {
		// 末尾に置いて、戻り先の画面より手前に描く。
		const motion = enterClass(motionOf(leavingRoute, props).name);

		children.push(screen(leaving, leavingRoute, false, false, props, motion, true));
	}

	return jsx("view", {
		className: props.className ?? "ruvo-router",
		style: {
			width: "100%",
			height: "100%",
			// 画面が外へ出る間だけ、はみ出しを隠して重ねる基準にする。
			position: leaving ? "relative" : undefined,
			overflow: leaving ? "hidden" : undefined,
		},
		children,
	});
}
