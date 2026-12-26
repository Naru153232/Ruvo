/**
 * 利用者ごとの短期トークンだけを端末で扱う。事業者と契約した共通の API キーは受け取らない。
 * トークンは画面、URL、ログ、例外の文に出さない。保存できない環境では、メモリにだけ置く。
 */
import type { NetworkResponse, NetworkService, SecretService } from "ruvo/device";

const KEY = "session";

/** 起動時の状態。`locked` は、値があっても OS がまだ読ませない状態。 */
export type Restored = "ready" | "none" | "locked" | "failed";
/** 利用上限や期限切れを、画面で別々に案内できる形で返す。 */
export type Summary =
	| { kind: "done"; text: string; }
	| { kind: "expired" | "forbidden" | "limited" | "failed"; };
/** `kept` が false なら、終了後にもう一度ログインが要る。 */
export type SignIn = { ok: boolean; kept: boolean; };
/** 端末からの消去と、サーバーでの失効は別々に失敗しうる。 */
export type SignOut = { removed: boolean; revoked: boolean; };

export interface Session {
	restore(): Promise<Restored>;
	signIn(user: string, code: string): Promise<SignIn>;
	summarize(text: string): Promise<Summary>;
	signOut(): Promise<SignOut>;
}

/** `DeviceError` の理由だけを読む。元の例外は外に渡さない。 */
function reason(error: unknown): string {
	return error instanceof Error && "code" in error ? String(error.code) : "io";
}

/** 応答の指定した項目が文字列のときだけ返す。 */
function field(answer: NetworkResponse, name: string): string | null {
	try {
		const data = answer.json() as Record<string, unknown> | null;
		const value = data?.[name];

		return typeof value === "string" && value !== "" ? value : null;
	} catch {
		return null;
	}
}

/** 通信と保存先を受け取る。テストでは両方を代役にする。`base` は公開してよい接続先。 */
export function createSession(
	network: NetworkService, secrets: SecretService, base: string,
): Session {
	let token: string | null = null;
	// ログアウトや切替の後に届いた古い結果を、今の利用者に使わないための番号。
	let generation = 0;

	/** 本文は JSON で送り、トークンはヘッダーにだけ入れる。 */
	function post(path: string, body: object, bearer: string | null): Promise<NetworkResponse> {
		const headers: Record<string, string> = { "content-type": "application/json" };

		if (bearer !== null) {
			headers.authorization = "Bearer " + bearer;
		}

		return network.request(base + path, { method: "POST", headers, body: JSON.stringify(body) });
	}

	/** 保存先から消えたことを確かめられたときだけ true。使えない環境には消す値がない。 */
	async function forget(): Promise<boolean> {
		if (!secrets.isAvailable()) {
			return true;
		}

		try {
			await secrets.remove(KEY);
			return true;
		} catch {
			return false;
		}
	}

	/** 端末に残すのは OS の保管場所が使えるときだけ。平文の保存先には切り替えない。 */
	async function keep(value: string): Promise<boolean> {
		if (!secrets.isAvailable()) {
			return false;
		}

		try {
			await secrets.set(KEY, value);
			return true;
		} catch {
			return false;
		}
	}

	/** サーバーが受け付けを確かめたときだけ true。 */
	async function revoke(value: string): Promise<boolean> {
		try {
			return (await post("/sessions/revoke", {}, value)).ok;
		} catch {
			return false;
		}
	}

	/** 起動時に一度呼ぶ。ロック中は消さずに、解除後にもう一度呼べるようにする。 */
	async function restore(): Promise<Restored> {
		const current = generation;

		if (!secrets.isAvailable()) {
			return "none";
		}

		try {
			const value = await secrets.get(KEY);

			if (current !== generation) {
				return token === null ? "none" : "ready";
			}

			token = value;
			return value === null ? "none" : "ready";
		} catch (error) {
			return reason(error) === "denied" ? "locked" : "failed";
		}
	}

	/**
	 * 先にメモリの値を捨てるので、消去や通信に失敗しても画面はすぐログアウトにできる。
	 * 復元前なら保存先から読んで失効させる。ここで古い値を残すと次の起動で戻ってしまう。
	 */
	async function signOut(): Promise<SignOut> {
		let value = token;
		let known = value !== null;

		token = null;
		generation++;

		if (value === null) {
			try {
				value = secrets.isAvailable() ? await secrets.get(KEY) : null;
				known = true;
			} catch {
				known = false;
			}
		}

		const [removed, revoked] = await Promise.all([
			forget(), value === null ? known : revoke(value),
		]);

		return { removed, revoked };
	}

	/** 前の利用者の値を消して失効させてから切り替える。消去に失敗しても、同じ名前への保存で上書きする。 */
	async function signIn(user: string, code: string): Promise<SignIn> {
		await signOut();

		const current = generation;
		let next: string | null = null;

		try {
			const answer = await post("/sessions", { user, code }, null);

			next = answer.ok ? field(answer, "token") : null;
		} catch {
			next = null;
		}

		if (next === null) {
			return { ok: false, kept: false };
		}

		if (current !== generation) {
			// 待つ間に別の操作があった。使わないトークンをサーバーに残さない。
			await revoke(next);
			return { ok: false, kept: false };
		}

		token = next;

		const kept = await keep(next);

		if (kept && current !== generation) {
			// 保存を待つ間にログアウトした。後から書いた値を残さない。
			if (token === null) {
				await forget();
			}

			return { ok: false, kept: false };
		}

		return { ok: true, kept };
	}

	/** 401 は期限切れか失効。使えない値を端末からも消し、ログインし直してもらう。 */
	async function summarize(text: string): Promise<Summary> {
		const value = token;

		if (value === null) {
			return { kind: "expired" };
		}

		try {
			const answer = await post("/summaries", { text }, value);

			if (answer.status === 401) {
				if (token === value) {
					token = null;
					generation++;
					await forget();
				}

				return { kind: "expired" };
			}

			if (answer.status === 403 || answer.status === 429) {
				return { kind: answer.status === 403 ? "forbidden" : "limited" };
			}

			const summary = answer.ok ? field(answer, "summary") : null;

			return summary === null || token !== value
				? { kind: "failed" }
				: { kind: "done", text: summary };
		} catch {
			return { kind: "failed" };
		}
	}

	return { restore, signIn, summarize, signOut };
}
