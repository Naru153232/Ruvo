/**
 * `@font-face` の別名と `url()` の同梱を検査する。
 *
 * 別名を指定した画面が、指定しない画面と違う字形になることを、画像の違いで確かめる。
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const cli = resolve(process.argv[2] ?? "target/release/ruvo");
const font = resolve("crates/ruvo-render-cpu/tests/golden/ruvo-test.ttf");
const scratch = mkdtempSync(join(tmpdir(), "ruvo-css-"));
const project = join(scratch, "page");
const face = '@font-face { font-family: "Alias"; src: url("./face/test.ttf") }';
const text = ".root { font-size: 64px; font-family: Alias, sans-serif }";
const app = [
	'import { Text } from "ruvo";',
	'import "./App.css";',
	"",
	"export default function App() {",
	'\treturn <Text class="root">HOA</Text>;',
	"}",
	"",
];

/** CSS を書き換えて描き、画像の中身を返す。 */
function draw(name: string, css: string): Buffer {
	const image = join(scratch, `${name}.png`);

	writeFileSync(join(project, "src/App.css"), css);
	execFileSync(cli, ["test", "--frozen", "--snapshot", image], { cwd: project, stdio: "inherit" });
	return readFileSync(image);
}

try {
	execFileSync(cli, ["init", project], { stdio: "inherit" });
	mkdirSync(join(project, "src/face"));
	copyFileSync(font, join(project, "src/face/test.ttf"));
	writeFileSync(join(project, "src/App.tsx"), app.join("\n"));

	const plain = draw("plain", text);
	const aliased = draw("aliased", `${face}\n${text}`);

	assert(!plain.equals(aliased), "@font-face の書体が使われていません");
	console.log("@font-face: 確認に成功しました");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
