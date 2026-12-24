// 権限が import した SDK から決まり、説明文を設定で置き換えられることを、CLI の判定で確かめる。
// 使い方: node --experimental-strip-types scripts/verify-permissions.ts <velix の CLI>
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const work = mkdtempSync(join(tmpdir(), "velix-permissions-"));
const app = join(work, "app");

/** CLI にパスを別々の引数で渡す。 */
function run(...args: string[]): string {
	return execFileSync(cli, args, { encoding: "utf8", timeout: 600000 });
}

/** 設定とソースを書き換えて、判定された機能を返す。 */
function inspect(config: string, source: string): Record<string, unknown> {
	writeFileSync(join(app, "velix.config.ts"), `export default { ${config} };\n`);
	writeFileSync(join(app, "src/App.tsx"), source);
	return JSON.parse(run("inspect", "--root", app, "--json")).nativeFeatures;
}

const useLocation = `import { Text } from "velix";
import { Location } from "velix/device";
/** 位置の SDK を使う。 */
export default function App() {
	return <Text>{Location.isAvailable() ? "対応" : "非対応"}</Text>;
}
`;

try {
	run("create", app);

	const plain = inspect("", `import { Text } from "velix";
/** 権限を使わない。 */
export default function App() {
	return <Text>なし</Text>;
}
`);

	assert.equal(plain.location, false);
	assert.equal(plain.camera, false);
	assert.equal(inspect("", useLocation).location, true);
	assert.equal(inspect('permissions: { messages: { location: "案内に使います。" } }', useLocation).location, true);
	assert.throws(() => inspect('permissions: { messages: { location: "" } }', useLocation));
	assert.throws(() => inspect('permissions: { messages: { microphone: "録音" } }', useLocation));
	console.log("権限の判定に成功しました");
} finally {
	rmSync(work, { recursive: true, force: true });
}
