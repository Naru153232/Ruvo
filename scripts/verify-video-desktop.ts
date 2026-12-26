/**
 * Windows と Linux の開発版で、同梱した動画を実際に再生し、届いた通知の順番を確かめる。
 *
 * 使い方: node scripts/verify-video-desktop.ts <ruvo の実行ファイル> <2 秒から 5 秒の動画の mp4>
 *
 * - 動画には、個人の映像ではなく合成したものを使う。次のコマンドで作れる
 *   ffmpeg -f lavfi -i testsrc2=size=320x180:rate=30 -f lavfi -i sine -t 3 -pix_fmt yuv420p clip.mp4
 * - 準備、再生、位置、終了の順に届くことと、開けないファイルで失敗が届くことを調べる
 * - Linux では画面 (`DISPLAY` か `WAYLAND_DISPLAY`) が必要。映像の見た目は確かめない
 */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

/** 開発用ホストの初回のビルドを含めて待つ上限（ミリ秒）。 */
const START_TIMEOUT = 900000;
/** 再生が終わるまで待つ上限（ミリ秒）。 */
const PLAY_TIMEOUT = 30000;

const platform = process.platform === "win32" ? "windows" : "linux";
const [cli, clip] = process.argv.slice(2);

assert(cli && clip, "ruvo の実行ファイルと、合成した mp4 を指定してください");

const work = mkdtempSync(join(tmpdir(), "ruvo-video-desktop-"));
const app = join(work, "app");

mkdirSync(join(app, "src"), { recursive: true });
mkdirSync(join(work, "node_modules"));
symlinkSync(resolve("packages/ruvo"), join(work, "node_modules/ruvo"), "junction");
copyFileSync("examples/counter/tsconfig.json", join(app, "tsconfig.json"));
copyFileSync(clip, join(app, "src/clip.mp4"));
writeFileSync(join(app, "src/broken.mp4"), "動画ではない文字列");
writeFileSync(
	join(app, "src/App.tsx"),
	`import { View } from "ruvo";
import { isVideoAvailable, Video } from "ruvo/video";
import broken from "./broken.mp4";
import clip from "./clip.mp4";

console.log("video available", isVideoAvailable());

let progressed = false;

export default function App() {
	return (
		<View>
			<Video
				src={clip}
				autoPlay
				muted
				style={{ width: 320, height: 180 }}
				onLoad={(event) => console.log("video load", event.width, event.height, event.duration)}
				onPlay={() => console.log("video play")}
				onProgress={() => {
					if (!progressed) {
						progressed = true;
						console.log("video progress");
					}
				}}
				onEnded={() => console.log("video ended")}
				onError={(error) => console.log("video error", error.code)}
			/>
			<Video
				src={broken}
				style={{ width: 80, height: 45 }}
				onError={(error) => console.log("broken error", error.code)}
			/>
		</View>
	);
}
`,
);

const server = spawn(resolve(cli), ["dev", platform, "--root", app], {
	env: { ...process.env, RUVO_SOURCE: resolve("."), XDG_DATA_HOME: join(work, "data") },
	stdio: ["ignore", "pipe", "pipe"],
});
let log = "";

for (const stream of [server.stdout, server.stderr]) {
	stream.setEncoding("utf8").on("data", (text: string) => {
		log += text;
	});
}

/** 出力に `text` が現れるまで待ち、現れた位置を返す。 */
async function expect(text: string, timeout = PLAY_TIMEOUT): Promise<number> {
	const until = Date.now() + timeout;

	while (!log.includes(text)) {
		assert(Date.now() < until && server.exitCode === null, `${text} がありません\n${log}`);
		await wait(100);
	}

	return log.indexOf(text);
}

try {
	await expect("video available true", START_TIMEOUT);
	const positions = [];

	for (const name of ["load", "play", "progress", "ended"]) {
		positions.push(await expect(`video ${name}`));
	}

	assert.deepEqual(
		positions,
		[...positions].sort((a, b) => a - b),
		`通知の順番が違います\n${log}`,
	);
	assert.match(log, /video load [1-9]\d* [1-9]\d* [\d.]+/, `動画の大きさがありません\n${log}`);
	await expect("broken error corrupt");
	assert(!log.includes("video error"), `再生に失敗しました\n${log}`);
} finally {
	server.kill();
	await wait(500);
	rmSync(work, { recursive: true, force: true });
}

console.log(`${platform} で動画の再生と通知を確かめました`);
