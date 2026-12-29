/** GitHub に通信せず、公開後の通知先、停止中、予行、失敗時の挙動を確認する。 */
import assert from "node:assert/strict";
import { test } from "node:test";
import { notifyCliMirror } from "./lib/notify-cli-mirror.ts";

const workflow = "repos/Naru153232/Ruvo-cli/actions/workflows/sync-npm.yml";

/** 呼び出しを記録して用意した応答を順に返す。 */
function simulate(dryRun: boolean, ...responses: (string | undefined)[]) {
	const calls: string[][] = [];
	const ok = notifyCliMirror(dryRun, (...args) => {
		calls.push(args);
		return responses.shift();
	});

	return { ok, calls };
}

test("予行では GitHub に連絡しない", () => {
	assert.deepEqual(simulate(true), { ok: true, calls: [] });
});

test("公開先の main にだけ再確認を依頼する", () => {
	assert.deepEqual(simulate(false, "active", ""), {
		ok: true,
		calls: [
			["GET", workflow, "--jq", ".state"],
			["POST", `${workflow}/dispatches`, "--raw-field", "ref=main"],
		],
	});
});

test("自動停止だけ再開する", () => {
	const resumed = simulate(false, "disabled_inactivity", "", "");

	assert.equal(resumed.ok, true);
	assert.deepEqual(resumed.calls[1], ["PUT", `${workflow}/enable`]);
	assert.equal(simulate(false, "disabled_manually").calls.length, 1);
	assert.equal(simulate(false, "disabled_inactivity", undefined).calls.length, 2);
});

test("認証や起動の失敗を通知元に返す", () => {
	assert.equal(simulate(false, undefined).ok, false);
	assert.equal(simulate(false, "active", undefined).ok, false);
});
