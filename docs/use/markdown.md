# Markdown

Ruvo 0.1.15 から使えます。Markdown の文章をそのまま表示する部品です。説明書、記事、利用規約、チャットの返事などに使います。

```tsx
import { Markdown, ScrollView } from "ruvo";

const source = `# はじめ方

次のコマンドでアプリを作ります。

\`\`\`sh
ruvo init my-app
cd my-app
ruvo dev web
\`\`\`

- [x] インストール
- [ ] 最初の画面

| OS | 対応 |
|---|:-:|
| iOS | ✓ |
`;

export default function App() {
	return (
		<ScrollView>
			<Markdown source={source} />
		</ScrollView>
	);
}
```

長い文章は、`.md` ファイルに書かなくても、上のように文字列で持てます。`fetch` で受け取った文章もそのまま渡せます。

## 対応する書き方

- [CommonMark](https://spec.commonmark.org/) 0.31 のすべて（見出し、段落、強調、リスト、引用、コード、リンク、画像、参照の定義、文字参照、HTML）
- GitHub の拡張（表、打ち消し線、タスクリスト、URL とメールアドレスの自動リンク）と脚注
- コードの色分け（`ts` `tsx` `js` `jsx` `sh` `bash` `html` `css` `json` `yaml` `toml` `diff` `python` `sql` `rust` `swift` `java` `kotlin` `c` `cpp` `go`）。ほかの言語は色を付けずに表示します。

## HTML

Ruvo は HTML を表示する部品を持たないので、よく使う要素を画面の部品に置き換えます。`p` `div` `h1`〜`h6` `br` `hr` `ul` `ol` `li` `blockquote` `pre` `code` `kbd` `table` `img` `a` `b` `strong` `i` `em` `del` `s` `details` `summary` に対応します。ほかの要素は中の文字だけを表示します。`script`、`style`、`iframe` などは中身ごと捨てます。HTML の `style` などの属性と、中のスクリプトは使いません。

## Props

[View の props](view.md) に加えて、次の props を使えます。

### `source`

表示する Markdown です。`<Markdown>{text}</Markdown>` のように、子に文字列で書くこともできます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | `""` | すべて |

### `gfm`

GitHub の拡張と脚注を読むかを指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `html`

中に書いた HTML を表示に使うかを指定します。`false` は HTML を捨てます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `highlight`

コードに色を付けるかを指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `copyable`

コードの枠にコピーのボタンを付けるかを指定します。クリップボードを使えない環境では、ボタンを出しません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `copyLabel`

コピーのボタンの文字です。コピーした後の文字は `copiedLabel` で指定します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | `"Copy"`、`"Copied"` | すべて |

### `onLinkPress`

リンクを押したときに呼びます。省略すると、`http`、`https`、`mailto`、`tel`、`sms` の URL を OS のアプリで開きます。画面の移動や、ページ内の `#見出し` へのリンクは、この関数で扱います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(href: string) => void` | なし | すべて |

### `resolveImage`

画像の URL を置き換えます。`https://` でない画像は、`import` した画像をここで返してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(src: string) => string \| undefined` | なし | すべて |

### `renderCode`

コードの枠を自分で描きます。`undefined` を返した枠は、いつもの見た目になります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(code, lang, info) => Child \| undefined` | なし | すべて |

### `renderHeading`

見出しを自分で描きます。`content` は書式を付けた中身です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(level, text, content) => Child \| undefined` | なし | すべて |

### `renderTable`

表を自分で描きます。`head` と `rows` は書式を付けた中身、`headText` と `rowsText` は文字だけです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(table) => Child \| undefined` | なし | すべて |

## 見た目

要素には `ruvo-md-p`、`ruvo-md-h1`、`ruvo-md-code`、`ruvo-md-pre`、`ruvo-md-tok-keyword` のようなクラスが付きます。アプリの CSS に同じクラスを書くと、既定の見た目より優先します。文字の色は周りから引き継ぐので、暗い配色でもそのまま使えます。

```css
.ruvo-md-link {
	color: #5b4bf0;
}
```

## 解析だけを使う

`parseMarkdown(source)` は、画面を作らずに文書の木を返します。目次を作るときなどに使います。

## 制限

- ページ内の `#見出し` への移動は自動では行いません。
- 表の列の幅はすべて同じです。
- 画像は段落の中でも、文字の行とは別の箱として並びます。
- 上付き文字と下付き文字（`sup`、`sub`）は、普通の大きさで表示します。
