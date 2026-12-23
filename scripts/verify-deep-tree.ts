/**
 * 要素を深く重ねても、画面なしのホストが異常終了しないことを確かめる。
 *
 * 使い方: node --experimental-strip-types scripts/verify-deep-tree.ts [velix の場所]
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-deep-"));
const project = join(scratch, "example");

/** `depth` 段の `View` の外側と内側に文字を置く画面を作る。 */
function screen(depth: number): string {
	return `
import { Text, View } from "velix";

let inner = <Text>内側</Text>;

for (let index = 0; index < ${depth}; index++) {
	inner = <View>{inner}</View>;
}

export default function App() {
	return <View><Text>外側</Text>{inner}</View>;
}
`;
}

/** 期待した表示があれば成功する。 */
function check(depth: number, ...labels: string[]): void {
	const expected = labels.flatMap((label) => ["--expect", label]);

	writeFileSync(join(project, "src/App.tsx"), screen(depth));
	execFileSync(cli, ["test", "--frozen", ...expected], { cwd: project, stdio: "pipe" });
}

try {
	execFileSync(cli, ["create", project], { stdio: "pipe" });
	check(200, "外側", "内側");
	// 上限を超えた部分は消えるが、外側の表示は残る。
	check(1000, "外側");
	console.log("深い要素: 成功");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
