/**
 * 共通の API キーをサーバーに残し、アプリが利用者ごとの短期トークンだけを使う流れを検証する。
 * サーバー、契約先、端末の保管場所はすべて代役で、値は実行ごとに作る架空の文字列を使う。
 * 実行例: node --experimental-strip-types scripts/verify-credentials.ts
 */
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { createSession } from "../examples/session/src/session.ts";
import type { Session } from "../examples/session/src/session.ts";
import { createNetworkMock } from "../packages/ruvo/src/data/network-mock.ts";
import type { Prepared } from "../packages/ruvo/src/data/network-data.ts";
import { createSecretMock } from "../packages/ruvo/src/data/secret-mock.ts";
import type { SecretService } from "../packages/ruvo/src/data/secret-data.ts";
import { LIFETIME, QUOTA, createCredentialServer } from "./lib/credential-server.ts";
import type { Upstream } from "./lib/credential-server.ts";

const base = "https://api.example.com";

/** 一回の検証で使う、互いに独立したサーバーと記録。 */
type World = {
	apiKey: string;
	codes: { nagisa: string; minato: string };
	/** アプリが送った内容と、受け取った内容。 */
	sent: Prepared[];
	received: string[];
	calls: Upstream[];
	logs: string[];
	clock: { now: number };
	fail: { upstream: boolean; network: boolean };
	network: ReturnType<typeof createNetworkMock>;
	open(secrets: SecretService): Session;
};

/** 値が漏れても区別できるように、すべて別の乱数にする。 */
function createWorld(): World {
	const apiKey = "fake-key-" + randomUUID();
	const codes = { nagisa: "fake-code-" + randomUUID(), minato: "fake-code-" + randomUUID() };
	const world = {
		apiKey, codes, sent: [] as Prepared[], received: [] as string[], calls: [] as Upstream[],
		logs: [] as string[], clock: { now: 0 }, fail: { upstream: false, network: false },
	};
	const handle = createCredentialServer({
		apiKey,
		users: {
			nagisa: { code: codes.nagisa, scopes: ["summarize"] },
			minato: { code: codes.minato, scopes: [] },
		},
		upstream(request) {
			world.calls.push(request);

			if (world.fail.upstream) {
				throw new Error("失敗した依頼 " + request.key);
			}

			return request.text.length + " 文字";
		},
		now: () => world.clock.now,
		log: (line) => { world.logs.push(line); },
	});
	const network = createNetworkMock((request) => {
		world.sent.push({ ...request });

		if (world.fail.network) {
			return "io";
		}

		const reply = handle(request);

		world.received.push(JSON.stringify(reply));
		return reply;
	});

	return { ...world, network, open: (secrets) => createSession(network, secrets, base) };
}

/** 最後に発行されたトークン。 */
function lastToken(world: World): string {
	const tokens = world.received.flatMap((item) => {
		const { body } = JSON.parse(item) as { body?: string };
		const token = body ? (JSON.parse(body) as { token?: string }).token : undefined;

		return token ? [token] : [];
	});

	assert(tokens.length > 0, "トークンが発行されていません");
	return tokens.at(-1)!;
}

/** 指定した操作だけが失敗する保管場所。ほかは代役と同じに動く。 */
function failing(
	base: SecretService, code: "denied" | "io", ...methods: ("get" | "set" | "remove")[]
): SecretService {
	const broken = createSecretMock(code);

	return {
		isAvailable: () => true,
		get: (key) => (methods.includes("get") ? broken : base).get(key),
		set: (key, value) => (methods.includes("set") ? broken : base).set(key, value),
		remove: (key) => (methods.includes("remove") ? broken : base).remove(key),
	};
}

/** ログインから再起動後の復元まで通り、共通のキーがアプリ側に届かない。 */
async function succeed(): Promise<void> {
	const world = createWorld();
	const secrets = createSecretMock();
	const session = world.open(secrets);

	assert.equal(await session.restore(), "none");
	assert.deepEqual(await session.signIn("nagisa", world.codes.nagisa), { ok: true, kept: true });
	assert.deepEqual(await session.summarize("波の音"), { kind: "done", text: "3 文字" });

	const again = world.open(secrets);

	assert.equal(await again.restore(), "ready");
	assert.equal((await again.summarize("海")).kind, "done");

	assert(world.calls.every((call) => call.key === world.apiKey));
	assert(world.calls.every((call) => call.url.startsWith("https://upstream.example.net/")));

	const token = lastToken(world);
	const visible = JSON.stringify([world.sent, world.received]);

	assert(!visible.includes(world.apiKey), "共通のキーがアプリとの通信に出ました");
	assert(world.sent.every((item) => !item.url.includes(token)), "URL にトークンが出ました");

	for (const secret of [world.apiKey, token, world.codes.nagisa]) {
		assert(!world.logs.join("\n").includes(secret), "サーバーの記録に秘密が出ました");
	}
}

/** 間違った確認コード、権限のない操作、余分な指定、回数の超過を区別して断る。 */
async function refuse(): Promise<void> {
	const world = createWorld();
	const session = world.open(createSecretMock());

	assert.equal((await session.signIn("nagisa", "違う値")).ok, false);
	assert.equal((await session.signIn("constructor", "違う値")).ok, false);
	assert.equal((await session.summarize("波")).kind, "expired");

	assert.equal((await session.signIn("minato", world.codes.minato)).ok, true);
	assert.equal((await session.summarize("波")).kind, "forbidden");
	assert.equal(world.calls.length, 0);

	assert.equal((await session.signIn("nagisa", world.codes.nagisa)).ok, true);
	assert.equal((await session.summarize("波".repeat(2_001))).kind, "failed");

	const headers = { authorization: "Bearer " + lastToken(world) };
	const body = JSON.stringify({ text: "波", url: "https://other.example.org/" });
	const extra = await world.network.request(base + "/summaries", { method: "POST", headers, body });

	assert.equal(extra.status, 400);

	for (const path of ["/key", "/config", "/summaries?url=https://other.example.org/"]) {
		const answer = await world.network.request(base + path, { method: "POST", headers, body: "{}" });

		assert.equal(answer.status, 404, path);
	}

	for (let count = 0; count < QUOTA; count++) {
		assert.equal((await session.summarize("波")).kind, "done");
	}

	assert.equal((await session.summarize("波")).kind, "limited");
	assert.equal(world.calls.length, QUOTA);
}

/** 期限切れとサーバー側の失効では、端末に残した値も消す。 */
async function expire(): Promise<void> {
	const world = createWorld();
	const secrets = createSecretMock();
	const session = world.open(secrets);

	await session.signIn("nagisa", world.codes.nagisa);
	world.clock.now += LIFETIME;
	assert.equal((await session.summarize("波")).kind, "expired");
	assert.equal(await secrets.get("session"), null);

	await session.signIn("nagisa", world.codes.nagisa);

	const headers = { authorization: "Bearer " + lastToken(world) };

	await world.network.request(base + "/sessions/revoke", { method: "POST", headers, body: "{}" });
	assert.equal((await session.summarize("波")).kind, "expired");
	assert.equal(await secrets.get("session"), null);
}

/** ログアウトと切替で、前の利用者の値が端末とサーバーのどちらでも使えなくなる。 */
async function leave(): Promise<void> {
	const world = createWorld();
	const secrets = createSecretMock();
	const session = world.open(secrets);

	/** 前のトークンをそのまま送り、受け付けるかを調べる。 */
	async function status(token: string): Promise<number> {
		const headers = { authorization: "Bearer " + token };
		const answer = await world.network.request(base + "/summaries", {
			method: "POST", headers, body: '{"text":"波"}',
		});

		return answer.status;
	}

	await session.signIn("nagisa", world.codes.nagisa);

	const first = lastToken(world);

	await session.signIn("minato", world.codes.minato);

	const second = lastToken(world);

	assert.notEqual(first, second);
	assert.equal(await secrets.get("session"), second);
	assert.equal(await status(first), 401);

	// 復元する前にログアウトしても、保存した値を失効させる。
	assert.deepEqual(await world.open(secrets).signOut(), { removed: true, revoked: true });
	assert.equal(await secrets.get("session"), null);
	assert.equal(await status(second), 401);

	await session.signIn("nagisa", world.codes.nagisa);
	world.fail.network = true;
	assert.deepEqual(await session.signOut(), { removed: true, revoked: false });
	assert.equal(await secrets.get("session"), null);
}

/** 保管場所がない、拒否された、ロック中の各場合に、別の保存先へ切り替えない。 */
async function degrade(): Promise<void> {
	const world = createWorld();
	const { nagisa } = world.codes;
	const missing = world.open(createSecretMock("unavailable"));

	assert.equal(await missing.restore(), "none");
	assert.deepEqual(await missing.signIn("nagisa", nagisa), { ok: true, kept: false });
	assert.equal((await missing.summarize("波")).kind, "done");
	assert.deepEqual(await missing.signOut(), { removed: true, revoked: true });

	const store = createSecretMock();
	const refused = world.open(failing(store, "denied", "set"));

	assert.deepEqual(await refused.signIn("nagisa", nagisa), { ok: true, kept: false });
	assert.equal(await store.get("session"), null);

	await store.set("session", "架空の値");
	assert.equal(await world.open(failing(store, "denied", "get")).restore(), "locked");
	assert.equal(await store.get("session"), "架空の値", "ロック中に値を消してはいけない");
	assert.equal(await world.open(failing(store, "io", "get")).restore(), "failed");

	const stuck = await world.open(failing(store, "denied", "get", "remove")).signOut();

	assert.deepEqual(stuck, { removed: false, revoked: false });
}

/** 契約先の失敗に含まれる値を、アプリへの応答とサーバーの記録に出さない。 */
async function hide(): Promise<void> {
	const world = createWorld();
	const session = world.open(createSecretMock());

	await session.signIn("nagisa", world.codes.nagisa);
	world.fail.upstream = true;
	assert.deepEqual(await session.summarize("波"), { kind: "failed" });
	assert(!JSON.stringify([world.received, world.logs]).includes(world.apiKey));
}

/** 応答を待つ間にログアウトしたら、後から届いたトークンを保存せずに失効させる。 */
async function race(): Promise<void> {
	const world = createWorld();
	const secrets = createSecretMock();
	const session = world.open(secrets);
	const entering = session.signIn("nagisa", world.codes.nagisa);

	while (world.sent.length === 0) {
		await Promise.resolve();
	}

	await session.signOut();
	assert.equal((await entering).ok, false);
	assert.equal(await secrets.get("session"), null);
	assert.equal(world.sent.at(-1)!.url, base + "/sessions/revoke");
}

await succeed();
await refuse();
await expire();
await leave();
await degrade();
await hide();
await race();
console.log("共通の API キーと利用者ごとの認証情報の分離を検証しました");
