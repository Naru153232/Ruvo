/**
 * CLI が自分と同じ版の SDK を選ぶことを、手元の npm の代わりで調べる。公開状況に左右されない。
 *
 * `node --experimental-strip-types scripts/verify-sdk-version.ts <ruvo の本体>`。
 * 先に `npm ci --prefix packages/ruvo` が必要。通信と実在する鍵は使わない。
 */
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repository = fileURLToPath(new URL("..", import.meta.url));
const ruvo = resolve(process.argv[2] ?? "ruvo");
const work = mkdtempSync(join(tmpdir(), "ruvo-sdk-version-"));
const version = JSON.parse(readFileSync(join(repository, "packages/ruvo/package.json"), "utf8")).version as string;

/** 非同期で実行する。同じプロセスの npm の代わりが応答できるようにする。 */
function run(cwd: string, args: string[], env: NodeJS.ProcessEnv): Promise<{ ok: boolean; output: string }> {
	return new Promise((done) => {
		const child = spawn(ruvo, args, { cwd, env });
		let output = "";

		child.stdout.on("data", (data) => (output += data));
		child.stderr.on("data", (data) => (output += data));
		child.on("close", (code) => done({ ok: code === 0, output }));
	});
}

/** 失敗したら、内容を付けて止める。 */
function expect(condition: boolean, message: string): void {
	if (!condition) {
		throw new Error(message);
	}
}

/** 指定のフォルダーを npm の配布形式にする。 */
function pack(folder: string): Buffer {
	const result = spawnSync("npm", ["pack", "--ignore-scripts", "--pack-destination", work], {
		cwd: folder,
		encoding: "utf8",
		shell: process.platform === "win32",
	});

	expect(result.status === 0, `npm pack が失敗しました\n${result.stderr}`);
	return readFileSync(join(work, result.stdout.trim().split("\n").at(-1) as string));
}

/** 型検査もする版にだけ、本物の SDK を入れる。 */
function fake(folder: string, sdkVersion: string): Buffer {
	const directory = join(work, folder);
	const sdk = join(repository, "packages/ruvo");
	const base = sdkVersion === version ? JSON.parse(readFileSync(join(sdk, "package.json"), "utf8")) : {};

	mkdirSync(join(directory, "src"), { recursive: true });
	if (sdkVersion === version) {
		cpSync(join(sdk, "src"), join(directory, "src"), { recursive: true });
	}
	writeFileSync(join(directory, "package.json"), JSON.stringify({ ...base, name: "@ruvodev/core", version: sdkVersion }));
	return pack(directory);
}

/** 渡した版だけを公開している npm の代わり。 */
async function registry(packages: Record<string, Record<string, Buffer>>) {
	const server = createServer((request, response) => {
		const path = decodeURIComponent(request.url ?? "/").slice(1);
		const [name, file] = path.split("/-/") as [string, string | undefined];
		const versions = packages[name];

		if (!versions) {
			response.writeHead(404).end("{}");
			return;
		}

		if (file) {
			response.end(versions[file.replace(".tgz", "")]);
			return;
		}

		const base = `http://${request.headers.host}/${name}/-/`;
		const body = {
			name,
			"dist-tags": { latest: Object.keys(versions).at(-1) },
			versions: Object.fromEntries(
				Object.entries(versions).map(([key, tarball]) => [
					key,
					{
						name,
						version: key,
						dist: { tarball: `${base}${key}.tgz`, shasum: createHash("sha1").update(tarball).digest("hex") },
					},
				]),
			),
		};

		response.setHeader("content-type", "application/json").end(JSON.stringify(body));
	});

	await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
	const { port } = server.address() as { port: number };

	return { url: `http://127.0.0.1:${port}/`, close: () => server.close() };
}

/** 毎回空のキャッシュを使う環境。 */
function environment(url: string, label: string, source: string): NodeJS.ProcessEnv {
	return {
		...process.env,
		RUVO_SOURCE: source,
		RUVO_HOME: join(work, `${label}-home`),
		RUVO_LANG: "en",
		CI: undefined,
		RUVO_NO_CONSOLIDATE: "1",
		RUVO_NO_UPDATE: "1",
		npm_config_registry: url,
		npm_config_cache: join(work, `${label}-npm`),
		CARGO_NET_OFFLINE: "true",
	};
}

/** アプリの SDK の版。 */
function installed(app: string): string {
	return JSON.parse(readFileSync(join(app, "node_modules/ruvo/package.json"), "utf8")).version;
}

try {
	const typescript = join(repository, "packages/ruvo/node_modules/typescript");
	const typescriptVersion = JSON.parse(readFileSync(join(typescript, "package.json"), "utf8")).version as string;
	const tools = { [typescriptVersion]: pack(typescript) };
	const old = fake("old", "0.0.1");
	// npm で配るソースの形。git の管理下ではない。
	const published = join(work, "source-package");

	cpSync(join(repository, "packages/ruvo/src"), join(published, "packages/ruvo/src"), { recursive: true });
	cpSync(join(repository, "packages/ruvo/package.json"), join(published, "packages/ruvo/package.json"));

	// 1. 公開されている SDK が古い。クローンの CLI は、手元の同じ版を使う。
	let server = await registry({ "@ruvodev/core": { "0.0.1": old }, typescript: tools });
	let env = environment(server.url, "clone", repository);
	let app = join(work, "clone-app");

	expect((await run(work, ["init", "clone-app"], env)).ok, "init が失敗しました");
	expect(installed(app) === version, "クローンの SDK が入っていません");
	const manifest = readFileSync(join(app, "package.json"), "utf8");

	expect(manifest.includes(`"npm:@ruvodev/core@<=${version}"`), "依存の指定が CLI の版以下になっていません");
	expect(!manifest.includes(repository) && !manifest.includes("file:"), "開発機の場所が残っています");

	for (const args of [["check"], ["test", "--expect", "Hello Ruvo"]]) {
		const result = await run(app, args, env);

		expect(result.ok, `${args[0]} が失敗しました\n${result.output}`);
	}

	// 以前の版の指定が残っていても直し、npm にある古い版ではなく手元の SDK を使う。
	const appManifest = join(app, "package.json");

	writeFileSync(appManifest, readFileSync(appManifest, "utf8").replace(`<=${version}`, "0.0.1"));
	expect((await run(app, ["check"], env)).ok, "更新後の check が失敗しました");
	expect(readFileSync(appManifest, "utf8").includes(`@<=${version}"`), "依存の指定が直っていません");
	expect(installed(app) === version, "手元の SDK が残っていません");

	// 2. npm の配布版でも、同じ版が公開される前は、付属のソースから入れる。
	env = environment(server.url, "early", published);
	app = join(work, "early-app");
	expect((await run(work, ["init", "early-app"], env)).ok, "公開前の init が失敗しました");
	expect(installed(app) === version, "付属の SDK が入っていません");
	server.close();

	// 3. 同じ版が公開されていれば、より新しい版があっても、同じ版を入れる。
	server = await registry({
		"@ruvodev/core": { [version]: fake("same", version), "999.0.0": fake("new", "999.0.0") },
		typescript: tools,
	});
	env = environment(server.url, "npm", published);
	app = join(work, "npm-app");
	await run(work, ["init", "npm-app"], env);
	expect(installed(app) === version, "CLI と同じ版が選ばれていません");

	// CLI が新しくなった後は、管理しているアプリの SDK を同じ版にし、`update` も同じ版を選ぶ。
	const manifestPath = join(app, "package.json");
	const current = readFileSync(manifestPath, "utf8");

	for (const args of [["check"], ["update"]]) {
		writeFileSync(manifestPath, current.replace(`@${version}"`, '@0.0.1"'));
		rmSync(join(app, "node_modules/ruvo"), { recursive: true });
		rmSync(join(app, "package-lock.json"), { force: true });
		// 古い SDK は npm の代わりにないので、置いたことにする。
		mkdirSync(join(app, "node_modules/ruvo"), { recursive: true });
		writeFileSync(join(app, "node_modules/ruvo/package.json"), '{"name":"@ruvodev/core","version":"0.0.1"}');
		const result = await run(app, args, { ...env, RUVO_NO_UPDATE: undefined });

		expect(result.ok, `${args[0]} が失敗しました\n${result.output}`);
		expect(installed(app) === version, `${args[0]} で SDK が CLI の版になりません`);
		expect(readFileSync(manifestPath, "utf8").includes(`@${version}"`), "依存の版が更新されていません");
	}

	// CLI の管理印がないアプリでも、古い公式 SDK を開発依存のまま更新できる。
	// 直接参照した場合にも別名の依存を勝手に増やさない。
	for (const name of ["ruvo", "@ruvodev/core"]) {
		const dir = join(work, name === "ruvo" ? "old-alias" : "old-core");
		const target = join(dir, "node_modules", name);
		const path = join(dir, "package.json");
		const spec = (name === "ruvo" ? "npm:@ruvodev/core@" : "") + "0.0.1";
		const json = JSON.stringify({ name: "old-app", private: true, devDependencies: { [name]: spec } });
		const args = ["inspect", "--entry", "app.ts", "--json"];

		mkdirSync(target, { recursive: true });
		writeFileSync(path, json);
		writeFileSync(join(dir, "app.ts"), "export default () => null;");
		writeFileSync(join(target, "package.json"), '{"name":"@ruvodev/core","version":"0.0.1"}');

		for (const skip of ["CI", "RUVO_NO_INSTALL", "RUVO_NO_UPDATE"]) {
			const result = await run(dir, args, { ...env, RUVO_NO_UPDATE: undefined, [skip]: "1" });

			expect(result.ok && readFileSync(path, "utf8") === json, skip + " でも依存が変わりました " + result.output);
		}

		const automatic = { ...env, RUVO_NO_UPDATE: undefined };
		const result = await run(dir, args, automatic);
		const updated = JSON.parse(readFileSync(path, "utf8"));

		expect(result.ok, result.output);
		expect(updated.devDependencies[name] === spec.replace("0.0.1", version) && !updated.dependencies,
			"開発依存の指定が違います " + JSON.stringify(updated) + result.output);
		const lock = join(dir, "package-lock.json");
		const locked = readFileSync(lock, "utf8");

		expect(JSON.parse(locked).packages["node_modules/" + name].version === version, "ロックが古いままです");
		const inspect = () => JSON.parse(readFileSync(join(target, "package.json"), "utf8"));

		expect(inspect().version === version && !inspect().ruvoDevelopment, "公開版に開発版の印が残っています");
		const switching = await run(dir, args, { ...automatic, RUVO_SOURCE: repository });

		expect(switching.ok && inspect().ruvoDevelopment, "手元の SDK に変わりません " + switching.output);
		const index = join(target, "src/index.ts");
		const original = readFileSync(index, "utf8");

		writeFileSync(index, "// 古い開発版");
		const latest = await run(dir, args, { ...automatic, RUVO_SOURCE: repository });

		expect(latest.ok && readFileSync(index, "utf8") === original, "同じ版の変更を取り込みません");
		const release = await run(dir, args, automatic);

		expect(release.ok && !inspect().ruvoDevelopment, "開発版から同じ番号の公開版に戻りません");
		expect(readFileSync(lock, "utf8") === locked, "開発版への切り替えでロックが変わりました");
	}

	// 4. 版を指定した既存のアプリは、その版のまま使う。
	const pinned = readFileSync(join(app, "package.json"), "utf8").replace('"ruvoSdk": "cli",', "").replace(version, "999.0.0");

	writeFileSync(join(app, "package.json"), pinned);
	rmSync(join(app, "node_modules"), { recursive: true });
	rmSync(join(app, "package-lock.json"), { force: true });
	await run(app, ["check"], env);
	expect(installed(app) === "999.0.0", "指定した版が置き換わりました");
	server.close();

	// 5. どこにも同じ版がなければ、版と復旧の方法を知らせる。
	server = await registry({ "@ruvodev/core": { "0.0.1": old }, typescript: tools });
	const empty = join(work, "empty-source");

	mkdirSync(empty);
	env = environment(server.url, "none", empty);
	const result = await run(work, ["init", "none-app"], env);

	expect(result.output.includes(`ruvo ${version}`) && result.output.includes("@ruvodev/cli@latest"), result.output);
	expect(!existsSync(join(work, "none-app/node_modules/ruvo")), "違う版の SDK が入りました");
	server.close();

	console.log("CLI と同じ版の SDK を選ぶことを確認しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
