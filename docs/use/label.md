# Label、Link、ShareLink

絵柄と文字の組、URL を開く文字、共有画面を開くボタンです。どの OS でも Ruvo が描きます。

```tsx
import { Label, Link, View } from "ruvo";
import { ShareLink } from "ruvo/share-link";

export default function App() {
	return (
		<View gap={12}>
			<Label icon="★" title="お気に入り" />
			<Link href="https://example.com" title="利用規約" />
			<ShareLink url="https://example.com" title="紹介">共有する</ShareLink>
		</View>
	);
}
```

`Link` は押した操作の中で [Linking.openURL](linking.md) を呼びます。`ShareLink` は [Share](share.md) を使うので、共有の機能がほかのアプリに入らないように `ruvo/share-link` から読み込みます。`Label` と `Link` は [View の props](view.md) も、`ShareLink` は [Button の props](button.md) も使えます。

## Props

### `icon`

`Label` の絵柄。文字列は 1 文字の絵柄として出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `title`

`Label` の文字。`Link` では `children` がないときの文字、`ShareLink` では共有する題名です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `href`

`Link` が開く URL。`https`、`http`、`mailto`、`tel`、`sms` を開けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `onPress`

`Link` は開く前に呼びます。`preventDefault` を呼ぶと開きません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event) => void` | なし | すべて |

### `onError`

`Link` と `ShareLink` で、開けなかったときに呼びます。共有画面を閉じただけのときは呼びません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(error: unknown) => void` | なし | すべて |

### `text`

`ShareLink` が共有する文章。`text` か `url` のどちらかが必要です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `url`

`ShareLink` が共有する `https` のリンク。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `onShared`

`ShareLink` の共有画面が閉じた後に呼びます。共有先で送れたかは分かりません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |
