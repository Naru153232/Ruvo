/** クローンから導入する開発版の番号。CLI と共通の試験データで形式を確かめる。 */
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** 符号なしの十進数だけを受け付け、壊れた記録や 32 ビットの上限からは 1 に戻す。 */
function nextNumber(text: string): number {
	const digits = text.replace(/^[ \t\r\n]+|[ \t\r\n]+$/g, "");
	const previous = Number(digits);

	return /^[0-9]+$/.test(digits) && previous < 0xffff_ffff ? previous + 1 : 1;
}

/** 登録先を指定して次の番号を保存する。保存できない環境でも導入は続ける。 */
export function recordBuild(home: string): number {
	const file = join(home, "dev-build");
	let number = 1;

	try {
		number = nextNumber(readFileSync(file, "utf8"));
	} catch {
		// 初めて入れるときはファイルがない。
	}

	try {
		mkdirSync(home, { recursive: true });
		writeFileSync(file, String(number));
	} catch {
		// 番号を残せなくても、導入は続ける。
	}

	return number;
}

/** Git の履歴が読める場合は短いコミット ID も表示する。 */
export function devVersion(root: string, home: string): string {
	const number = recordBuild(home);
	const commit = spawnSync("git", ["rev-parse", "--short", "HEAD"], { cwd: root, encoding: "utf8" });

	return commit.status === 0 ? `dev.${number} ${commit.stdout.trim()}` : `dev.${number}`;
}
