# コーディング規約

UTF-8、LF、末尾改行 1 つ。インデントはタブ 1 つで 4 桁、原則 100 桁以内とする。
YAML と生成物は形式の制約に従う。Rust は cargo fmt で整形する。

機能ごとに分割し、関数は 50 行、ファイルは 300 行を目安にする。ファイル先頭に目的、
関数の前には非公開のものも含めて役割を日本語で書く。複雑な処理では制約や判断理由を示す。
コメント構文のない JSON と自動生成物は除く。

- Rust の関数・変数・モジュールは snake_case、型・トレイトは UpperCamelCase、
  定数は SCREAMING_SNAKE_CASE。回復可能な失敗には Result を使う。
  FFI に panic を伝播させない。公開範囲を絞り、所有権と解放時点を明確にする。
- TypeScript は strict、関数・変数は camelCase、型・コンポーネントは PascalCase。
  公開関数に戻り値の型を付け、型は import type で取り込む。未知の入力には unknown を使う。
  ダブルクォート、セミコロン、複数行の末尾カンマを使う。
- CSS のクラスと変数には小文字のケバブケースを使う。対応範囲と制限を記録する。

## 読みやすい書き方

- 条件分岐とループは、本体が 1 文でも波括弧で囲む。`if (条件) continue;` や
  `if (条件) throw ...;` のように一行で書かない。`for`、`for...of`、`for...in`、`while` も同じ。
- `{` の次の行から 1 段下げて本体を書く。`{` の直後に空行は入れない。
  閉じ波括弧 `}` は独立した行に置く。
- 初期化、宣言、検査、集計など、処理のまとまりの間に空行を 1 行入れる。
  本体の先頭の宣言と次の処理の間、処理の後に `if` やループを始める前も空ける。
  内側の `if` やループでも同じにする。
- 長い式は、条件や引数などの意味の単位で改行する。
- 各言語の標準フォーマッタの出力と、日本語コメントの規約を優先する。
  この書き方のためにフォーマッタを無効にしない。
- 新しいコードと、機能の修正で触る行は最初からこの書き方にする。
  既存コードの整形だけの変更は、機能の修正と別の PR にし、動作を変えない。

```ts
for (const file of files) {
	const text = readFileSync(file, "utf8");
	const links = findLinks(text);

	checked += links.length;

	if (links.length === 0) {
		continue;
	}

	for (const link of links) {
		const target = resolveLink(file, link);

		if (!existsSync(target)) {
			throw new Error(`リンク先がありません: ${link}`);
		}
	}
}
```
