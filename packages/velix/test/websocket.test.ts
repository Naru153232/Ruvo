// Socket の依頼の順、出来事の受け渡し、引数の検査を、ホストの代役で確かめる。
import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

installMockHost();

const engine = (globalThis as any).__velix;
const sent: any[][] = [];
const commit = engine.commit.bind(engine);

engine.hostInfo = { name: "ios", websocket: true };
engine.commit = (ops: any[][]) => {
	for (const op of ops) {
		if (op[0] === "service") {
			sent.push(op);
		} else {
			commit([op]);
		}
	}
};

const { Socket } = await import("velix/websocket");

/** 指定した操作の、最後の依頼を返す。 */
function last(method: string): any[] {
	return sent.filter((op) => op[2] === "socket" && op[3] === method).at(-1)!;
}

/** 待っている受信に出来事を返す。 */
function event(value: unknown): void {
	engine.deviceResult({ id: last("receive")[1], value: JSON.stringify(value) });
}

test("Socket はホストの出来事を順に知らせる", () => {
	const seen: unknown[] = [];
	const socket = Socket.connect("wss://example.com/live", {
		onOpen: () => seen.push("open"),
		onMessage: (data) => seen.push(data),
		onClose: (code, reason) => seen.push([code, reason]),
	});

	assert.deepEqual(last("open").slice(5), ["wss://example.com/live"]);
	assert.throws(() => socket.send("early"), { code: "unavailable" });

	event({ type: "open" });
	socket.send("hello");
	assert.deepEqual(last("send").slice(5), ["hello"]);

	event({ type: "message", data: "こんにちは" });
	socket.close(3000);
	assert.deepEqual(last("close").slice(5), ["3000"]);
	assert.throws(() => socket.send("late"), { code: "unavailable" });

	const receives = sent.filter((op) => op[3] === "receive").length;

	event({ type: "close", code: 3000, reason: "" });
	assert.deepEqual(seen, ["open", "こんにちは", [3000, ""]]);
	assert.equal(sent.filter((op) => op[3] === "receive").length, receives);
});

test("Socket は平文の宛先と使えない番号を拒否し、数を制限する", () => {
	assert.throws(() => Socket.connect("ws://example.com"), { code: "invalid" });
	assert.throws(() => Socket.connect("wss://user@example.com"), { code: "invalid" });

	const sockets = Array.from({ length: 4 }, () => Socket.connect("wss://example.com"));

	assert.throws(() => Socket.connect("wss://example.com"), { code: "busy" });
	assert.throws(() => sockets[0].close(1001), { code: "invalid" });
});
