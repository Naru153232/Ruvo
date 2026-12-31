/**
 * 使い方のガイド (docs/use) に載せた、アプリ一式の例をそのまま型検査する。
 * 最初の TSX のコードブロックが `export default` を持つガイドだけを対象にし、部品の断片は除く。
 * 画像などの素材を読み込む例は、素材がないため対象にしない。
 * 名前を付けない CSS の読み込みは、その行だけを除いて検査する。
 *
 * 使い方: node --experimental-strip-types scripts/verify-guides.ts [ruvo の実行ファイル]
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { guideFiles, snippet, withApp } from "./lib/app-test.ts";

const folder = "docs/use";
const checked: string[] = [];

withApp((app) => {
	for (const name of readdirSync(folder).sort()) {
		if (!name.endsWith(".md")) {
			continue;
		}

		const files = guideFiles(join(folder, name));

		if (files.has("index.ts")) {
			// 別の例へ起動用のファイルや共有状態を残さない。
			withApp((example) => {
				for (const [path, source] of files) {
					example.writeFile(path, source);
				}

				example.check();
			});
			checked.push(name);
			continue;
		}

		let code: string;

		try {
			code = snippet(join(folder, name));
		} catch {
			// コードブロックのないガイドは対象にしない。
			continue;
		}

		const usesFile = /from "\.\/[^"]+\.(?:pdf|png|jpe?g|gif|webp|svg|mp3|mp4|wav|css)"/.test(code);
		// 別のファイルを読み込む例も、単独では型検査できないので対象にしない。
		const usesModule = /import\("\./.test(code);

		if (!code.includes("export default") || usesFile || usesModule) {
			continue;
		}

		console.log("検査", name);
		// 見た目だけの CSS は素材がないため取り除き、型と画面の記述を検査する。
		app.write(code.replace(/^import "\.\/[^"]+\.css";\n/gm, ""));
		app.check();
		checked.push(name);
	}
});
console.log("ガイドの例 " + checked.length + " 件の型検査が通りました");
