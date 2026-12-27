# PdfView

PDF を、画面の中の要素の位置に表示します。

```tsx
import { useState } from "ruvo";
import { Text, View } from "ruvo";
import { PdfView } from "ruvo/pdf-view";

export default function App() {
	const [page, setPage] = useState(1);
	const [pages, setPages] = useState<number | null>(null);

	return (
		<View style="flex: 1">
			<PdfView
				style="flex: 1"
				src="https://example.com/guide.pdf"
				page={page}
				onPageChange={setPage}
				onLoad={(event) => setPages(event.pages)}
				fallback={<Text>この環境では PDF を表示できません</Text>}
			/>
			<Text>{page} / {pages ?? "?"}</Text>
		</View>
	);
}
```

[View の props](view.md) も使えます。子は置けません。高さを省くと 300px です。

## Props

### `src`

https の URL、`import` した PDF、`{ file: "名前" }`、`{ data, name }` のどれか。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `DocumentSource` | なし | すべて |

### `page`

見せるページ。1 から数えます。値を変えるとそのページへ移ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `onPageChange(page)`

利用者がめくって、今のページが変わったとき。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(page: number) => void` | なし | すべて |

### `scale`

`"fit"` で幅に合わせます。数は元の大きさに対する倍率。省略すると `"fit"`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"fit" \| number` | `"fit"` | すべて |

### `onLoad({ pages })` `onError`

開けたときの枚数と、失敗。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event) => void` | なし | すべて |

### `fallback`

使えない環境で表示するもの。`isPdfAvailable()` で分かります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

## 渡せるもの

- `import guide from "./guide.pdf"` で同梱した PDF を `src` に渡せます。
- `{ file: "名前" }` は [ruvo/files](../api/files.md) で保存したファイルです。`ruvo/files` を使うアプリだけで読めます。
- `{ data }` の `data` は `Uint8Array` です。同じ中身なら同じ配列を渡してください。別の配列は、別の PDF として開き直します。
- 大きさは、URL が 100MiB、同梱と `data` が 8MiB、`file` が 4MiB までです。超えると `onError` に `too_large` が届きます。
- `http://` の URL は設定の [`allowHttp`](network.md#http-で通信する) があるときだけ開きます。

## OS ごとの表示

- iOS と macOS は PDFKit です。使わないアプリには組み込みません。`ruvo dev` でも使えます。
- Android は OS の機能でページを画像にして、縦の一覧で表示します。使わないアプリには組み込みません。指での拡大、文字の選択、PDF の中のリンクは使えず、パスワード付きの PDF は開けません。大きさは `scale` で変えます。
- Windows と Linux は `fallback` を表示します。
- Web はブラウザの PDF の表示です。`onPageChange` は届かず、`pages` は `null` です。`page` と `scale` を変えると開き直します。相手のサイトが埋め込みを断ると表示されません。
- 重ねた表示は、Modal などが重なる間は隠れます。
