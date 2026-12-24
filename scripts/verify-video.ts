/**
 * Video 部品を使うアプリだけに、動画の処理と Android の通信の権限が入ることを確かめる。
 * 作業フォルダにはテスト専用の一時ディレクトリを使い、動画は中身のない合成のファイルにする。
 *
 * 使い方: node scripts/verify-video.ts [velix の実行ファイル]
 */
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

const cli = resolve(process.argv[2] ?? "target/release/velix");
const scratch = mkdtempSync(join(tmpdir(), "velix-video-"));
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

/** 先頭の箱だけを持つ mp4 を作る。再生はできないが、同梱の判定には足りる。 */
function emptyMovie(): Buffer {
	const box = Buffer.alloc(16);

	box.writeUInt32BE(16, 0);
	box.write("ftypisom", 4);
	box.writeUInt32BE(512, 12);
	return box;
}

/** 入口を書き換えて、判定したモジュールと機能を読む。 */
function inspect(app: string): Inspection {
	writeFileSync(join(project, "src/App.tsx"), app);
	return JSON.parse(run("inspect", "--json")) as Inspection;
}

try {
	execFileSync(cli, ["create", "example"], { cwd: scratch, stdio: "inherit" });
	writeFileSync(join(project, "src/clip.mp4"), emptyMovie());

	const playing = inspect(`import { View } from "velix";
import { Video } from "velix/video";
import clip from "./clip.mp4";

export default function App() {
	return (
		<View>
			<Video src={clip} autoPlay muted loop fit="cover" />
		</View>
	);
}
`);

	assert.equal(playing.nativeFeatures.video, true, "動画を使うアプリ");
	assert.equal(playing.nativeFeatures.audio, false, "動画だけのアプリに音声の機能は要らない");
	assert(playing.modules.some((item) => item.id === "velix/video"));
	assert(playing.modules.some((item) => item.id === "velix/media"));

	const still = inspect(`import { Text } from "velix";

export default function App() {
	return <Text>動画なし</Text>;
}
`);

	assert.equal(still.nativeFeatures.video, false, "動画を使わないアプリ");
	assert(!still.modules.some((item) => item.id === "velix/media"));

	run("check");
	console.log("動画の組み込みを確かめました");
} finally {
	rmSync(scratch, { recursive: true, force: true });
}
