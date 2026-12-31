// ブロックと行内の解析をまたぐ構文と、公開している解析関数の互換性を確かめる。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { MarkdownDocument, MarkdownOptions } from "ruvo/markdown";
import { applyHtml } from "ruvo/markdown-html";
import { decodeEntities, parseMarkdown, plainText } from "ruvo/markdown-parser";

test("文書の後ろで定義した参照を、引用内のタスク、リンク、画像で共有する", () => {
	const document: MarkdownDocument = parseMarkdown([
		"# **見出し** &amp; _題_",
		"",
		"> - [x] [資料][r]",
		"> - [ ] ![補足 **太字**][r]",
		"",
		"[R]: /file \"資料\"",
	].join("\r\n"));
	const [heading, quote] = document.children;

	assert.equal(heading?.type, "heading");
	assert.equal(plainText(heading.children), "見出し & 題");
	assert.equal(quote?.type, "blockquote");
	const list = quote.children[0];

	assert.equal(list?.type, "list");
	assert.deepEqual(list.items.map((item) => item.checked), [true, false]);
	assert.deepEqual(list.items.map((item) => item.children[0]), [
		{ type: "paragraph", children: [
			{ type: "link", href: "/file", title: "資料", children: [{ type: "text", value: "資料" }] },
		] },
		{ type: "paragraph", children: [
			{ type: "image", src: "/file", title: "資料", alt: "補足 太字" },
		] },
	]);
});

test("表の中の強調と脚注を読み、脚注の中も参照順に番号を付ける", () => {
	const source = "A | B\n:- | -:\n~~削除~~ | 参照[^a]\n\n[^b]: 第二\n\n[^a]: 第一[^b]";
	const { children, footnotes } = parseMarkdown(source);
	const table = children[0];

	assert.equal(table?.type, "table");
	assert.deepEqual(table.align, ["left", "right"]);
	assert.deepEqual(table.rows[0]![0], [{ type: "delete", children: [{ type: "text", value: "削除" }] }]);
	assert.deepEqual(table.rows[0]![1]![1], { type: "footnote", label: "A", number: 1 });
	assert.deepEqual(footnotes.map(({ label, number }) => [label, number]), [["A", 1], ["B", 2]]);
	assert.deepEqual(parseMarkdown("参照[^a]").footnotes, []);
});

test("GFM を無効にすると打ち消し線と自動リンクは文字のまま残る", () => {
	const source = "~~a~~ www.example.invalid";
	const options: MarkdownOptions = { gfm: false };
	const block = parseMarkdown(source).children[0];

	assert.equal(block?.type, "paragraph");
	assert.deepEqual(block.children.map((entry) => entry.type), ["delete", "text", "link"]);
	assert.deepEqual(parseMarkdown(source, options).children, [
		{ type: "paragraph", children: [{ type: "text", value: source }] },
	]);
});

test("コードの中では書式を変換せず、HTML は表示用に変換するときだけ文字参照を読む", () => {
	const source = "\tcode\n\n~~~ts note\n**a**\n~~~\n\n<div>&amp;</div>";
	const document = parseMarkdown(source);

	assert.deepEqual(document.children, [
		{ type: "code_block", lang: "", info: "", value: "code\n" },
		{ type: "code_block", lang: "ts", info: "ts note", value: "**a**\n" },
		{ type: "html_block", value: "<div>&amp;</div>" },
	]);
	assert.deepEqual(applyHtml(document).children[2], {
		type: "paragraph", children: [{ type: "text", value: "&" }],
	});
	assert.equal(decodeEntities("&amp; &#x23; &#35;"), "& # #");
});
