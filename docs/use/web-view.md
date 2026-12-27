# WebView

Web のページを、画面の中の要素の位置に表示します。アプリの画面そのものは Ruvo の部品で作り、WebView は規約や埋め込みの表示など、既にある Web のページに使います。

```tsx
import { useState } from "ruvo";
import { Button, Text, View } from "ruvo";
import { WebView } from "ruvo/web-view";
import type { WebViewHandle } from "ruvo/web-view";

export default function App() {
	const [page, setPage] = useState<WebViewHandle | null>(null);
	const [title, setTitle] = useState("");

	return (
		<View style="flex: 1">
			<Text>{title}</Text>
			<WebView
				style="flex: 1"
				src="https://example.com"
				allowedHosts={["example.com", "*.example.com"]}
				onReady={setPage}
				onLoad={(event) => setTitle(event.title)}
				onError={(error) => setTitle(error.code)}
				fallback={<Text>この環境では表示できません</Text>}
			/>
			<Button onPress={() => page?.goBack()}>戻る</Button>
		</View>
	);
}
```

[View の props](view.md) も使えます。子は置けません。高さを省くと 300px です。

## Props

### `src`

開く URL。`http://` は設定の [`allowHttp`](network.md#http-で通信する) があるときだけ開きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `html`

URL の代わりに見せる HTML。`src` があれば使いません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `allowedHosts`

ページの中から移れるホスト名。`example.com` か `*.example.com`。省くとどこへでも移れます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string[]` | なし | すべて |

### `allowsLink(url)`

ページの中から移る前に呼びます。`true` を返した行き先だけを開きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(url: string) => boolean` | なし | すべて |

### `onLoadStart` `onLoad` `onError`

読み込みの開始、完了 (`url` と `title`)、失敗。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event) => void` | なし | すべて |

### `onNavigate`

URL、題名、`canGoBack`、`canGoForward` が変わったとき。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: WebViewNavigation) => void` | なし | すべて |

### `onMessage`

ページが `window.ruvo.postMessage(値)` で送った値 `data` と、送り元 `origin`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: WebViewMessage) => void` | なし | すべて |

### `onReady`

操作の窓口 `goBack()` `goForward()` `reload()` `stop()` `evaluate(code)` を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(handle: WebViewHandle) => void` | なし | すべて |

### `fallback`

使えない環境で表示するもの。`isWebViewAvailable()` で分かります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

## ページとやり取りする

```tsx
import { WebView } from "ruvo/web-view";

const html = `<button onclick="window.ruvo.postMessage({ count: 1 })">送る</button>`;

export default function App() {
	return <WebView html={html} onMessage={({ data, origin }) => console.log(origin, data)} />;
}
```

- どのページもメッセージを送れます。`origin` を確かめ、`data` の形も調べてから使ってください。`html` のページの `origin` は空です。
- `evaluate(code)` は JSON にできる結果を返します。利用者の入力をそのまま `code` に混ぜないでください。
- 渡す値は全体で 1MiB、ページからの一つのメッセージは 64KiB までです。超えたメッセージは届きません。

## 安全のための制限

- 開けるのは `https://` のページだけです。`file:` などのほかの形式は開きません。
- `allowedHosts` と `allowsLink` は、ページの中からの移動に効きます。アプリが `src` に書いた URL の最初の読み込みは対象外です。ページの中の画像やスクリプトの通信も止めません。
- `allowsLink` の返事が 10 秒ないときは、移動を断ります。

## OS ごとの表示

- iOS と macOS は WebKit の表示を描画面の上に重ねます。使わないアプリには組み込みません。`ruvo dev` でも使えます。
- Android は OS の WebView を重ねます。使わないアプリには組み込みません。`src` のページでは、ページの最初のスクリプトの時点で `window.ruvo` がまだないことがあります。`evaluate()` は、コードが失敗したときも `null` を返します。
- Windows と Linux は `fallback` を表示します。
- Web は `sandbox` を付けた `iframe` です。相手のサイトが埋め込みを断ると表示されず、失敗も分かりません。`allowedHosts`、`allowsLink`、`goBack()`、`goForward()`、`stop()` は効かず、`evaluate()` は `unavailable` で失敗します。`title` は空です。
- Web でほかのサイトから値を送るには、そのページで `parent.postMessage({ ruvo: JSON.stringify(値) }, "アプリの origin")` を呼びます。`html` のページには `window.ruvo` を自動で入れます。
- 重ねた表示は、Modal などが重なる間は隠れます。
