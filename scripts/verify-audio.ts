/**
 * 音声の再生を使うアプリだけに、再生の処理と Android の通信の権限が入ることを確かめる。
 * 作業フォルダにはテスト専用の一時ディレクトリを使い、音声は合成した無音のファイルにする。
 *
 * 使い方: node scripts/verify-audio.ts [velix の実行ファイル]
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-audio-"));
const project = join(scratch, "example");

/** velix inspect --json のうち、照合に使う項目。 */
type Inspection = {
	modules: { id: string }[];
	nativeFeatures: Record<string, boolean>;
};

/** 標準出力を文字列で受け取る。 */
function run(...args: string[]): string {
	return execFileSync(cli, args, {
		cwd: project,
		encoding: "utf8",
		stdio: ["ignore", "pipe", "inherit"],
	});
}

/** 1 秒の無音の WAV（8 kHz、8 ビット、モノラル）を作る。 */
function silence(): Buffer {
	const samples = 8000;
	const header = Buffer.alloc(44);

	header.write("RIFF", 0);
	header.writeUInt32LE(36 + samples, 4);
	header.write("WAVEfmt ", 8);
	header.writeUInt32LE(16, 16);
	header.writeUInt16LE(1, 20);
	header.writeUInt16LE(1, 22);
	header.writeUInt32LE(8000, 24);
	header.writeUInt32LE(8000, 28);
	header.writeUInt16LE(1, 32);
	header.writeUInt16LE(8, 34);
	header.write("data", 36);
	header.writeUInt32LE(samples, 40);
	return Buffer.concat([header, Buffer.alloc(samples, 0x80)]);
}

/** 入口を書き換えて、判定したモジュールと機能を読む。 */
function inspect(app: string): Inspection {
	writeFileSync(join(project, "src/App.tsx"), app);
	return JSON.parse(run("inspect", "--json")) as Inspection;
}

try {
	execFileSync(cli, ["create", "example"], { cwd: scratch, stdio: "inherit" });
	writeFileSync(join(project, "src/chime.wav"), silence());

	const playing = inspect(`import { Button } from "velix";
import { Audio } from "velix/device";
import chime from "./chime.wav";

const sound = Audio.load(chime, { loop: true });

export default function App() {
	return <Button onPress={() => sound.play()}>{sound.status}</Button>;
}
`);

	assert.equal(playing.nativeFeatures.audio, true, "音声を使うアプリ");
	assert(playing.modules.some((item) => item.id === "velix/audio"));
	assert(playing.modules.some((item) => item.id === "velix/media"));

	const silent = inspect(`import { Text } from "velix";

export default function App() {
	return <Text>音なし</Text>;
}
`);

	assert.equal(silent.nativeFeatures.audio, false, "音声を使わないアプリ");
	assert(!silent.modules.some((item) => item.id === "velix/media"));

	run("check");
	console.log("音声の組み込みを確かめました");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
