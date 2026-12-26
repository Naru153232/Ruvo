/**
 * 共通の API キーをサーバーだけに置く形を示す、検証用の代役。通信せず、値は呼び出し側が渡す。
 * 実際のサーバーでは、キーをシークレット管理から読み、利用者とトークンをデータベースに置く。
 */
import { createHash, randomBytes, timingSafeEqual } from "node:crypto";

/** アプリから届いた依頼。 */
export type Incoming = {
	method: string;
	url: string;
	headers: Record<string, string>;
	body: string | null;
};
export type Reply = { status: number; body?: string };
/** 契約先に送る依頼。宛先と操作はサーバーが決める。 */
export type Upstream = { url: string; key: string; text: string };
export type User = { code: string; scopes: string[] };

type Options = {
	/** 事業者と契約した共通の API キー。応答、記録、例外に入れない。 */
	apiKey: string;
	users: Record<string, User>;
	/** 契約先の代役。失敗は例外で表す。 */
	upstream: (request: Upstream) => string;
	/** 期限を確かめるために進められる時計。 */
	now: () => number;
	/** 運用の記録。経路と状態だけを渡す。 */
	log: (line: string) => void;
};
type Entry = { user: string; expires: number };

export const LIFETIME = 15 * 60_000;
export const QUOTA = 3;
const WINDOW = 60_000;
const ATTEMPTS = 5;
const MAX_TEXT = 2_000;
const MAX_BODY = 8_192;
const ORIGIN = "https://api.example.com";

/** サーバーの保存先が漏れても使えないように、トークンはハッシュで持つ。 */
function digest(value: string): string {
	return createHash("sha256").update(value).digest("hex");
}

/** 比べる時間から、一致した長さを推測させない。 */
function matches(actual: string, expected: string): boolean {
	return timingSafeEqual(Buffer.from(digest(actual)), Buffer.from(digest(expected)));
}

/** 決めた名前の文字列だけを受け付ける。`url` や `model` など余分な指定は断る。 */
function read(body: string | null, names: string[]): Record<string, string> | null {
	if (body === null || Buffer.byteLength(body) > MAX_BODY) {
		return null;
	}

	try {
		const data: unknown = JSON.parse(body);

		if (!data || typeof data !== "object" || Array.isArray(data)) {
			return null;
		}

		const keys = Object.keys(data).sort();
		const valid = keys.join() === [...names].sort().join()
			&& Object.values(data).every((value) => typeof value === "string");

		return valid ? data as Record<string, string> : null;
	} catch {
		return null;
	}
}

/** 独立した状態を持つサーバーを作る。 */
export function createCredentialServer(options: Options): (request: Incoming) => Reply {
	const sessions = new Map<string, Entry>();
	const usage = new Map<string, { start: number; count: number }>();

	/** 一定時間の回数を数え、上限を超えたら false。 */
	function spend(name: string, limit: number): boolean {
		const time = options.now();
		const last = usage.get(name);
		const current = last && time - last.start < WINDOW ? last : { start: time, count: 0 };

		current.count++;
		usage.set(name, current);
		return current.count <= limit;
	}

	/** 確認コードを照合し、短い期限のトークンを発行する。 */
	function signIn(body: string | null): Reply {
		const data = read(body, ["user", "code"]);

		if (!data) {
			return { status: 400 };
		}

		if (!spend("sign-in:" + data.user, ATTEMPTS)) {
			return { status: 429 };
		}

		const user = Object.hasOwn(options.users, data.user) ? options.users[data.user] : null;

		if (!user || !matches(data.code, user.code)) {
			return { status: 401 };
		}

		const token = randomBytes(32).toString("base64url");

		sessions.set(digest(token), { user: data.user, expires: options.now() + LIFETIME });
		return { status: 200, body: JSON.stringify({ token }) };
	}

	/** 認証の後に、操作の権限、入力、回数の順に確かめてから契約先を呼ぶ。 */
	function summarize(user: string, body: string | null): Reply {
		if (!options.users[user].scopes.includes("summarize")) {
			return { status: 403 };
		}

		const data = read(body, ["text"]);

		if (!data || data.text === "" || data.text.length > MAX_TEXT) {
			return { status: 400 };
		}

		if (!spend("summarize:" + user, QUOTA)) {
			return { status: 429 };
		}

		try {
			const summary = options.upstream({
				url: "https://upstream.example.net/v1/summaries", key: options.apiKey, text: data.text,
			});

			return { status: 200, body: JSON.stringify({ summary }) };
		} catch {
			// 契約先のエラーにはキーや内部の宛先が含まれることがあるので、中身を渡さない。
			return { status: 502 };
		}
	}

	/** 期限を過ぎたトークンは見つけた時に消す。 */
	function authenticate(headers: Record<string, string>): [string, Entry] | null {
		const [, token] = /^Bearer ([\w-]+)$/.exec(headers.authorization ?? "") ?? [];
		const id = digest(token ?? "");
		const entry = sessions.get(id);

		if (!entry) {
			return null;
		}

		if (entry.expires <= options.now()) {
			sessions.delete(id);
			return null;
		}

		return [id, entry];
	}

	/** 決めた経路だけに答える。キーを返す経路は作らない。 */
	function route(request: Incoming): [Reply, string] {
		const known = ["/sessions", "/sessions/revoke", "/summaries"];
		const path = known.find((item) => request.url === ORIGIN + item);

		if (!path || request.method !== "POST") {
			return [{ status: 404 }, "unknown"];
		}

		if (path === "/sessions") {
			return [signIn(request.body), path];
		}

		const found = authenticate(request.headers);

		if (!found) {
			return [{ status: 401 }, path];
		}

		const [id, { user }] = found;

		if (path === "/sessions/revoke") {
			sessions.delete(id);
			return [{ status: 204 }, path];
		}

		return [summarize(user, request.body), path];
	}

	return (request) => {
		const [reply, path] = route(request);

		options.log(path + " " + reply.status);
		return reply;
	};
}
