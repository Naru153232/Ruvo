/**
 * 表示した文字の選択を、画面なしのホストで確かめる。段落をまたぐ選択、`user-select`、
 * ボタンの上からのドラッグ、端での自動スクロールを調べる。
 *
 * 使い方: node --experimental-strip-types scripts/verify-text-selection.ts [velix の場所]
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-selection-"));
const project = join(scratch, "example");

const css = `
.screen { width: 400px; height: 300px; overflow: hidden; }
.row { height: 40px; font-size: 16px; line-height: 40px; }
.fixed { user-select: none; }
.list { height: 120px; overflow: auto; }
`;

const app = `
import { Button, Text, View } from "velix";
import "./app.css";

const rows = Array.from({ length: 40 }, (_, index) => "行" + index);

export default function App() {
	return (
		<View className="screen">
			<Text className="row">alpha</Text>
			<Text className="row fixed">secret</Text>
			<Text className="row">omega</Text>
			<Button className="row">押す</Button>
			<View className="list">
				{rows.map((row) => <Text key={row} className="row">{row}</Text>)}
			</View>
		</View>
	);
}
`;

/** ドラッグした後の選択が一致すれば成功する。 */
function drag(path: string, selected: string): void {
	const actions = ["--drag", path, "--expect-selected", selected];

	execFileSync(cli, ["test", "--frozen", "--size", "400x300", ...actions], {
		cwd: project,
		stdio: "pipe",
	});
}

try {
	execFileSync(cli, ["create", project], { stdio: "pipe" });
	writeFileSync(join(project, "src/app.css"), css);
	writeFileSync(join(project, "src/App.tsx"), app);

	// 段落の右の余白まで動かすと、その行の終わりまで選ぶ。
	drag("1,20,390,20", "alpha");
	// 選べない行を挟んでも、コピーする文字に含めない。
	drag("1,20,390,100", "alpha\nomega");
	// 逆向きに動かしても、書かれた順につなぐ。
	drag("390,100,1,20", "alpha\nomega");
	drag("1,60,390,60", "");
	drag("200,140,390,100", "");

	// 一覧の下端で止めると、最初に見えていた3行より先まで選択が伸びる。
	const visible = ["行0", "行1", "行2"].join("\n");

	assert.throws(() => drag("1,170,390,278", visible), "自動スクロールしていません");
	console.log("文字の選択: 成功");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
