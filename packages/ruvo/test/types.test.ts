/**
 * アプリの型と Node.js の型を、それぞれの tsconfig で調べる。
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const sdk = fileURLToPath(new URL("..", import.meta.url));

/** 一時フォルダーの 1 ファイルを型検査する。`.d.ts` の中の誤りも見逃さない。 */
function typecheck(file: string, source: string, options: object): void {
	// node の型と ruvo の自己参照が見つかるように、SDK の中に一時フォルダーを作る。
	const directory = mkdtempSync(join(sdk, "node_modules/.types-"));

	try {
		const compilerOptions = {
			target: "es2022",
			strict: true,
			noEmit: true,
			skipLibCheck: false,
			allowImportingTsExtensions: true,
			jsx: "react-jsx",
			jsxImportSource: "ruvo",
			lib: ["es2022"],
			...options,
		};

		writeFileSync(join(directory, "tsconfig.json"), JSON.stringify({ compilerOptions, include: [file] }));
		writeFileSync(join(directory, file), source);
		const result = spawnSync(process.execPath, [join(sdk, "node_modules/typescript/bin/tsc"), "-p", directory], {
			encoding: "utf8",
		});

		assert.equal(result.status, 0, result.stdout);
	} finally {
		rmSync(directory, { recursive: true, force: true });
	}
}

test("Node.js の型がないアプリで performance と公開設定を使える", () => {
	const source = `export default function App() {
	const now: number = performance.now();
	const url: string = import.meta.env.RUVO_PUBLIC_API_URL;

	// @ts-expect-error アプリに Node.js の型は持ち込まない。
	process.env;
	// @ts-expect-error 接頭辞のない名前は読めない。
	import.meta.env.API_KEY;

	return <text>{now + url}</text>;
}
`;
	const paths = {
		ruvo: [join(sdk, "src/index.ts")],
		"ruvo/*": [join(sdk, "src/*.ts")],
	};

	typecheck("App.tsx", source, { module: "preserve", moduleResolution: "bundler", types: [], paths });
});

/** ブラウザ標準の機能を使うソース。 */
const web = `import { state } from "ruvo";

export const value = state("");

export async function load(): Promise<void> {
	const controller = new AbortController();
	const url = new URL("/a", "https://example.com");
	const response = await fetch(url, {
		method: "POST", headers: { "x-a": btoa("a") }, body: new TextEncoder().encode("a"), signal: controller.signal,
	});
	const size: number = (await response.arrayBuffer()).byteLength;
	const id: string = crypto.randomUUID();

	value.value = response.ok ? \`\${size}\${id}\${response.headers.get("x-b") ?? ""}\` : structuredClone(url.href);
}
`;

test("ブラウザ標準の機能を、DOM の型がなくても、あっても使える", () => {
	const paths = { ruvo: [join(sdk, "src/index.ts")], "ruvo/*": [join(sdk, "src/*.ts")] };
	const options = { module: "preserve", moduleResolution: "bundler", types: [], paths };

	typecheck("main.ts", web, options);
	typecheck("main.ts", web, { ...options, lib: ["es2022", "dom", "dom.iterable"], skipLibCheck: true });
	typecheck("main.ts", web, { ...options, types: ["node"], skipLibCheck: true });
	typecheck("main.ts", web, { module: "nodenext", types: ["node"] });
});

test("Node.js の型と一緒に読み込んでも競合しない", () => {
	const source = `import { state } from "ruvo";

export const now: number = performance.now();
export const value = state(0);
`;

	typecheck("main.ts", source, { module: "nodenext", types: ["node"] });
});
