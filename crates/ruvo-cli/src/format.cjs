/**
 * 公式 TypeScript の言語サービスで、アプリのソースとプロジェクト設定を整形する。
 * アプリのコードを実行せず、生成された宣言ファイルとリンクは変更しない。
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");
const ts = require(process.argv[1]);
const check = process.argv[2] === "check";
const root = process.cwd();
// CLI が決めた表示言語。
const japanese = process.argv[3] === "ja";
const sources = new Map();

/** UTF-8 のソースだけを扱い、内容を壊す可能性がある別のエンコードは拒否する。 */
function read(file) {
	const bytes = fs.readFileSync(file);
	const text = bytes.toString("utf8");

	if (!Buffer.from(text).equals(bytes)) {
		throw Error(file + (japanese ? " は UTF-8 ではありません" : " is not UTF-8"));
	}

	return text;
}

/** パッケージ内の依存や出力を除き、リンク先に入らない。 */
function visit(folder) {
	for (const entry of fs.readdirSync(folder, { withFileTypes: true })) {
		if (entry.name.startsWith(".") || ["node_modules", "target", "dist"].includes(entry.name)) {
			continue;
		}

		const file = path.join(folder, entry.name);

		if (entry.isDirectory()) {
			visit(file);
		}

		if (entry.isFile() && /\.[jt]sx?$/i.test(file) && !/\.d\.ts$/i.test(file)) {
			sources.set(file, read(file));
		}
	}
}

const style = {
	indentSize: 4,
	tabSize: 4,
	indentStyle: ts.IndentStyle.Smart,
	convertTabsToSpaces: false,
	newLineCharacter: "\n",
	trimTrailingWhitespace: true,
	insertSpaceAfterCommaDelimiter: true,
	insertSpaceAfterSemicolonInForStatements: true,
	insertSpaceBeforeAndAfterBinaryOperators: true,
	insertSpaceAfterKeywordsInControlFlowStatements: true,
	insertSpaceAfterFunctionKeywordForAnonymousFunctions: true,
	insertSpaceAfterOpeningAndBeforeClosingNonemptyBraces: true,
	insertSpaceAfterOpeningAndBeforeClosingJsxExpressionBraces: false,
	semicolons: ts.SemicolonPreference.Insert,
	indentSwitchCase: true,
};

/** エディターと同じ編集手順を使い、後方から置換して位置のずれを防ぐ。 */
function formatted(service, file, text) {
	const [error] = service.getSyntacticDiagnostics(file);

	if (error) {
		throw Error(path.relative(root, file) + " TS" + error.code + " " +
			ts.flattenDiagnosticMessageText(error.messageText, "\n"));
	}

	const edits = service.getFormattingEditsForDocument(file, style);

	for (const { span, newText } of edits.reverse()) {
		text = text.slice(0, span.start) + newText + text.slice(span.start + span.length);
	}

	return text.replace(/[\r\n]*$/, "\n");
}

/** 保存中に編集されたファイルを上書きしない。書き込みが完了してから入れ替える。 */
function replace(file, text) {
	const stat = fs.lstatSync(file);

	if (!stat.isFile() || fs.realpathSync(file) !== file || read(file) !== sources.get(file)) {
		throw Error((japanese ? "整形中にファイルが変わりました " : "The file changed while formatting ") + file);
	}

	const dir = fs.mkdtempSync(path.join(path.dirname(file), ".ruvo-format-"));
	const next = path.join(dir, "source");

	try {
		fs.writeFileSync(next, text, { mode: stat.mode, flag: "wx" });
		fs.renameSync(next, file);
	} finally {
		fs.rmSync(dir, { recursive: true, force: true });
	}
}

/** すべてのファイルの整形案を作成してから、検査または保存を行う。 */
function main() {
	const src = path.join(root, "src");

	if (!fs.lstatSync(src).isDirectory()) {
		throw Error(japanese ? "src ディレクトリが必要です" : "A src directory is required");
	}

	visit(src);
	const config = path.join(root, "ruvo.config.ts");

	if (fs.lstatSync(config, { throwIfNoEntry: false })?.isFile()) {
		sources.set(config, read(config));
	}

	const service = ts.createLanguageService({
		...ts.sys,
		// ts.sys は真偽値、サービスは関数を求める。大文字小文字を区別する OS で呼ばれて失敗する。
		useCaseSensitiveFileNames: () => ts.sys.useCaseSensitiveFileNames,
		getCurrentDirectory: () => root,
		getCompilationSettings: () => ({ allowJs: true, noLib: true, jsx: ts.JsxEmit.Preserve }),
		getDefaultLibFileName: ts.getDefaultLibFilePath,
		getScriptFileNames: () => [...sources.keys()],
		getScriptVersion: () => "1",
		getScriptSnapshot: (file) => sources.has(file) ? ts.ScriptSnapshot.fromString(sources.get(file)) : undefined,
	});
	const changes = new Map();

	for (const [file, text] of sources) {
		const result = formatted(service, file, text);

		if (text !== result) {
			changes.set(file, result);
		}
	}

	service.dispose();

	for (const [file, text] of changes) {
		if (!check) {
			replace(file, text);
		}

		console.log(path.relative(root, file));
	}

	console.log(japanese
		? "検査 " + sources.size + " 件、" + (check ? "差分 " : "整形 ") + changes.size + " 件"
		: "Checked " + sources.size + " files, " + changes.size + (check ? " differ" : " formatted"));

	if (check && changes.size) {
		process.exitCode = 1;
	}
}

try {
	main();
} catch (error) {
	console.error(error.message);
	process.exitCode = 1;
}
