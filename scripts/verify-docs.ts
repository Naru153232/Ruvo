/**
 * 説明書に載せたリポジトリ内のリンクをたどる。
 * コード例と外部サイト、アプリの生成先は検査の対象にしない。
 */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const guides: string[] = [];

/** ルート直下と docs 以下の Markdown だけを列挙する。 */
function collect(directory: string): void {
	for (const item of readdirSync(directory, { withFileTypes: true })) {
		const file = join(directory, item.name);

		if (item.isDirectory() && (directory !== root || item.name === "docs")) {
			collect(file);
		} else if (item.isFile() && item.name.endsWith(".md")) {
			guides.push(file);
		}
	}
}

collect(root);

const failures = [];
let checked = 0;

for (const file of guides) {
	const body = readFileSync(file, "utf8").replace(/^```[^\n]*\n[\s\S]*?^```\s*$/gm, "");

	for (const [, link] of body.matchAll(/\]\(([^\s)]+)\)/g)) {
		if (/^(?:[a-z]+:|#)/i.test(link)) {
			continue;
		}

		const path = resolve(dirname(file), decodeURIComponent(link.split(/[?#]/)[0]));
		const parts = relative(root, path).split(sep);

		if (parts[0] === ".." || !existsSync(path)) {
			failures.push(relative(root, file) + " → " + link);
		}

		checked++;
	}
}

if (failures.length) {
	throw new Error("リンク先を確認してください\n" + failures.join("\n"));
}

console.log(guides.length + " 文書のローカルリンク " + checked + " 件を確認しました");
