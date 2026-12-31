// Video の再生の属性が、ホストへの指示と通知の受け取りになることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const engine = (globalThis as any).__ruvo;

engine.hostInfo = { ...engine.hostInfo, video: true };

// 代役の Engine は再生の指示を知らないので、ここで取り分ける。
const commands: any[][] = [];
const commit = engine.commit;

engine.commit = (ops: any[][]) => {
	commands.push(...ops.filter((op) => op[0] === "media"));
	commit.call(engine, ops.filter((op) => op[0] !== "media"));
};

const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");
const { Video } = await import("ruvo/video");

test("Video sends volume, rate and paused, and reports load and progress", () => {
	const seen: unknown[] = [];

	render(jsx(Video, {
		src: "https://example.com/a.mp4",
		volume: 0.5,
		rate: 3,
		paused: false,
		onLoad: (event: unknown) => seen.push(event),
		onProgress: (event: unknown) => seen.push(event),
	}));

	const id = commands[0]![1];

	assert.deepEqual(commands.map((op) => op.slice(2)), [
		["open", "video", "https://example.com/a.mp4"],
		["volume", 0.5],
		["rate", 2],
		["play"],
	]);
	engine.mediaEvent({ id, type: "ready", duration: 10, width: 4, height: 2 });
	engine.mediaEvent({ id, type: "time", time: 1 });
	assert.deepEqual(seen, [{ duration: 10, width: 4, height: 2 }, { position: 1, duration: 10 }]);
});

test("Video は準備完了を通知できなくても、その再生を一度だけ閉じる", () => {
	render(null);
	commands.length = 0;
	let progress = 0;

	assert.throws(() => render(jsx(Video, {
		src: "ruvo-asset:clip.mp4",
		autoPlay: true,
		onReady: () => { throw new Error("通知失敗"); },
		onProgress: () => { progress++; },
	})), /通知失敗/);

	const id = commands.find((op) => op[2] === "open")![1];

	engine.mediaEvent({ id, type: "time", time: 1 });
	render(null);
	engine.mediaEvent({ id, type: "time", time: 2 });
	assert.equal(progress, 0);
	assert.deepEqual(commands.filter((op) => op[2] === "close"), [["media", id, "close"]]);
});
