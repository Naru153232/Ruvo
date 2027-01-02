/**
 * 作業ツリーの CLI と SDK で空のアプリを作り、型検査が通るかを調べる。
 * SDK の型の漏れは SDK 自身の型検査では見つからないので、公開の前に利用者と同じ形で確かめる。
 */
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";

/** コマンドを実行し、失敗したら例外にする。 */
function run(cwd: string, command: string, args: string[], env: NodeJS.ProcessEnv): void {
	const result = spawnSync(command, args, { cwd, env, stdio: "inherit" });

	if (result.status !== 0) {
		throw new Error(`${command} ${args.join(" ")} が失敗しました`);
	}
}

/** 本物の npm の場所を返す。代役より前の PATH で調べる。 */
function findNpm(): string {
	const result = spawnSync("sh", ["-c", "command -v npm"], { encoding: "utf8" });

	if (result.status !== 0) {
		throw new Error("npm が見つかりません");
	}

	return result.stdout.trim();
}

/**
 * `ruvo init` した直後のアプリで `ruvo check` を実行する。失敗は例外にする。
 * 利用者のキャッシュや公開中の版には触れない。macOS と Linux で使う。
 */
export function checkNewApp(root: string): void {
	if (!existsSync(join(root, "packages/ruvo/node_modules/typescript"))) {
		run(root, "npm", ["ci", "--prefix", "packages/ruvo"], process.env);
	}

	const target = resolve(root, process.env.CARGO_TARGET_DIR ?? "target");

	run(root, "cargo", ["build", "--locked", "--release", "-p", "ruvo-cli"], {
		...process.env,
		CARGO_TARGET_DIR: target,
	});

	const work = mkdtempSync(join(tmpdir(), "ruvo-app-check-"));

	try {
		const bin = join(work, "bin");
		const stub = join(root, "scripts/lib/npm-stub.ts");

		// `npm install` だけを代役にして、公開前の作業ツリーの SDK を使わせる。
		mkdirSync(bin);
		writeFileSync(join(bin, "npm"), `#!/bin/sh\nexec node --experimental-strip-types "${stub}" "$@"\n`);
		chmodSync(join(bin, "npm"), 0o755);

		const env: NodeJS.ProcessEnv = {
			...process.env,
			PATH: [bin, join(target, "release"), process.env.PATH].join(delimiter),
			RUVO_VERIFY_NPM: findNpm(),
			RUVO_VERIFY_SOURCE: root,
			RUVO_SOURCE: root,
			RUVO_HOME: join(work, "home"),
			RUVO_NO_UPDATE: "1",
		};
		const cli = join(target, "release/ruvo");

		delete env.npm_config_user_agent;
		run(work, cli, ["init", "app"], env);
		run(join(work, "app"), cli, ["check"], env);
	} finally {
		rmSync(work, { recursive: true, force: true });
	}
}
