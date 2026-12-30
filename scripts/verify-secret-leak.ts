/**
 * 公開設定と秘密情報の境界を、毎回作り直す架空の値で調べる。実在する鍵と `.env` は使わない。
 *
 * 一時アプリを Web と headless で作り、配布物、キャッシュ、型、診断、`inspect`、開発時に
 * 配るデータに、公開してはいけない値がないことを確かめる。失敗の表示は場所と項目だけで、
 * 値は出さない。
 *
 * 調べるのは、架空の値がそのままの文字で現れるかどうかだけである。開発者がソースに直接
 * 書いた値や、圧縮、符号化した値は見つけられない。
 *
 * 使い方: node --experimental-strip-types scripts/verify-secret-leak.ts <ruvo の実行ファイル>
 */
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-leak-"));
const app = join(work, "app");
const home = join(work, "home");

/** 見分けられる架空の値を作る。 */
function fake(label: string): string {
	return `fake-${label}-${randomBytes(12).toString("hex")}`;
}

/** アプリに出てよい値。 */
const published = `https://${fake("public")}.example.invalid/`;

/** どの出力にもあってはいけない値。 */
const forbidden = {
	"未参照の公開値": fake("unused"),
	"未登録の公開名の値": fake("unlisted"),
	"非公開の値": fake("private"),
	"署名の合言葉": fake("signing"),
	"隠しファイルの値": fake("dotfile"),
};

/** `dev` だけが使う値。配布物と保存した結果にはあってはいけない。 */
const developmentOnly = fake("dev-only");

const env = {
	...process.env,
	RUVO_HOME: home,
	RUVO_LANG: "en",
	RUVO_NO_UPDATE: "1",
	RUVO_ANDROID_KEYSTORE_PASSWORD: forbidden["署名の合言葉"],
};

/** CLI の出力。失敗してもよい呼び出しは `status` を見る。 */
function ruvo(cwd: string, ...args: string[]): { status: number | null; output: string } {
	const result = spawnSync(cli, args, { cwd, env, encoding: "utf8", timeout: 600_000 });

	return { status: result.status, output: result.stdout + result.stderr };
}

/** 成功するはずの呼び出し。失敗したら、値を出さずにコマンドだけを示す。 */
function succeed(...args: string[]): string {
	const result = ruvo(app, ...args);

	assert.equal(result.status, 0, `ruvo ${args[0]} が失敗しました`);
	return result.output;
}

/** 通常のファイルを順に返す。作業ツリーの SDK を指すリンクは辿らない。 */
function files(folder: string): string[] {
	return readdirSync(folder).flatMap((name) => {
		const path = join(folder, name);
		const kind = lstatSync(path);

		if (kind.isDirectory()) {
			return name === "node_modules" ? [] : files(path);
		}

		return kind.isFile() ? [path] : [];
	});
}

/** 見つかった場所と項目の一覧。値そのものは入れない。 */
function findings(sources: Map<string, Buffer | string>, markers: Record<string, string>): string[] {
	const found: string[] = [];

	for (const [place, data] of sources) {
		for (const [label, value] of Object.entries(markers)) {
			if (data.includes(value)) {
				found.push(`${place}: ${label}`);
			}
		}
	}

	return found;
}

/** 開発サーバーを起動し、ブラウザの代わりに接続して、最初の更新を受け取る。 */
async function developmentUpdate(): Promise<string> {
	const server = spawn(cli, ["dev", "web", "--no-open"], { cwd: app, env, detached: true });
	let log = "";

	server.stdout.on("data", (data) => (log += data));
	server.stderr.on("data", (data) => (log += data));

	try {
		const page = await new Promise<string>((done, fail) => {
			const limit = setTimeout(() => fail(new Error("開発サーバーが始まりません")), 600_000);
			const watch = setInterval(() => {
				const found = log.match(/http:\/\/127\.0\.0\.1:\d+\//);

				if (found) {
					clearTimeout(limit);
					clearInterval(watch);
					done(found[0]);
				} else if (server.exitCode !== null) {
					clearTimeout(limit);
					clearInterval(watch);
					fail(new Error("開発サーバーが終了しました"));
				}
			}, 100);
		});
		const response = await fetch(`${page}__ruvo/dev.json`, { headers: { "X-Ruvo-Dev": "1" } });

		assert.equal(response.status, 200, "開発の接続設定を取得できません");
		const settings = await response.json() as { url: string; token: string };
		const socket = new WebSocket(settings.url);

		try {
			return await new Promise<string>((done, fail) => {
				const limit = setTimeout(() => fail(new Error("更新が届きません")), 60_000);

				socket.onopen = () => socket.send(JSON.stringify({
					type: "hello", protocol: 1, token: settings.token, platform: "web",
				}));
				socket.onerror = () => fail(new Error("開発サーバーに接続できません"));
				socket.onmessage = (event) => {
					const text = String(event.data);

					if (text.includes('"type":"update"')) {
						clearTimeout(limit);
						done(text);
					}
				};
			});
		} finally {
			socket.close();
		}
	} finally {
		// cargo などの子プロセスも残さないように、まとめて止める。
		if (process.platform === "win32") {
			server.kill();
		} else {
			process.kill(-server.pid!, "SIGTERM");
		}
	}
}

try {
	assert.equal(ruvo(work, "init", "app").status, 0, "ruvo init が失敗しました");

	const ignored = readFileSync(join(app, ".gitignore"), "utf8").split("\n");

	for (const line of [".env", ".env.*", "!.env.example"]) {
		assert(ignored.includes(line), `雛形の .gitignore に ${line} がありません`);
	}

	writeFileSync(join(app, "ruvo.config.ts"), `import { defineConfig } from "ruvo/config";

export default defineConfig({
	publicEnv: ["RUVO_PUBLIC_API_URL", "RUVO_PUBLIC_UNUSED"],
	secretEnv: [],
});
`);
	writeFileSync(join(app, ".env"), [
		`RUVO_PUBLIC_API_URL=${published}`,
		`RUVO_PUBLIC_UNUSED=${forbidden["未参照の公開値"]}`,
		`RUVO_PUBLIC_UNLISTED=${forbidden["未登録の公開名の値"]}`,
		`SERVER_SECRET=${forbidden["非公開の値"]}`,
		"",
	].join("\n"));
	writeFileSync(join(app, ".env.local"), `RUVO_PUBLIC_API_URL=${developmentOnly}\n`);
	mkdirSync(join(app, "fonts"), { recursive: true });
	writeFileSync(join(app, "fonts/.env"), forbidden["隠しファイルの値"]);

	const screen = `import { Text, type JSXElement } from "ruvo";

export default function App(): JSXElement {
	return <Text>{import.meta.env.RUVO_PUBLIC_API_URL}</Text>;
}
`;

	writeFileSync(join(app, "src/App.tsx"), screen);

	/** 利用者が書いた入力は、検査の対象から除く。 */
	const inputs = new Set([".env", ".env.local", "fonts/.env"]);
	const outputs = new Map<string, Buffer | string>();

	for (const args of [["check"], ["test", "--expect", published], ["inspect", "--json"], ["build", "web"]]) {
		outputs.set(`ruvo ${args[0]} の出力`, succeed(...args));
	}

	// 失敗の診断にも、値を出さない。
	for (const [label, source] of [
		["未登録の名前の診断", screen.replace("RUVO_PUBLIC_API_URL", "RUVO_PUBLIC_UNLISTED")],
		["非公開の名前の診断", screen.replace("RUVO_PUBLIC_API_URL", "SERVER_SECRET")],
		["隠しファイルの診断", `import value from "../fonts/.env.json";\n${screen}export const x = value;\n`],
	]) {
		writeFileSync(join(app, "fonts/.env.json"), JSON.stringify(forbidden["隠しファイルの値"]));
		inputs.add("fonts/.env.json");
		writeFileSync(join(app, "src/App.tsx"), source);

		const result = ruvo(app, "check");

		assert.notEqual(result.status, 0, `${label}: check が成功しました`);
		outputs.set(label, result.output);
	}

	writeFileSync(join(app, "src/App.tsx"), screen);

	const saved = [...files(app), ...files(home)].filter((path) => !inputs.has(relative(app, path)));

	for (const path of saved) {
		outputs.set(relative(work, path), readFileSync(path));
	}

	const everything = { ...forbidden, "開発専用の値": developmentOnly };

	assert.deepEqual(findings(outputs, everything), [], "公開してはいけない値が出力にあります");

	const distributed = files(join(app, "dist/web"));

	assert(distributed.some((path) => readFileSync(path).includes(published)), "公開値が配布物にありません");

	// 開発時は `.env.local` の値を使う。それ以外の非公開の値は、開発のデータにも入れない。
	const update = await developmentUpdate();

	assert(update.includes(developmentOnly), "開発の更新に開発用の公開値がありません");
	assert.deepEqual(findings(new Map([["開発の更新", update]]), forbidden), []);

	// 値を混ぜた配布物を、この検査が確実に見つけることを確かめる。
	const planted = join(app, "dist/web/planted.js");

	writeFileSync(planted, `"${forbidden["非公開の値"]}"`);
	const report = findings(new Map([["planted.js", readFileSync(planted)]]), everything);

	assert.deepEqual(report, ["planted.js: 非公開の値"]);
	assert(!report.join().includes(forbidden["非公開の値"]));
} finally {
	rmSync(work, { recursive: true, force: true });
}

console.log("公開設定と秘密の値の境界を確認しました");
