# 折りたたみ端末

折り目の位置と開き具合を `useViewport()` の `fold` で受け取ります。折り目がない端末では `null` です。

```tsx
import { Row, Text, View, useViewport } from "velix";

export default function App() {
	const { width, fold } = useViewport();

	// 縦の折り目で分かれているときだけ、左右に分けて表示する。
	if (!fold?.separating || fold.height < fold.width) {
		return <Text>一覧と詳細</Text>;
	}

	return (
		<Row>
			<View style={{ width: `${fold.x}px`, marginRight: `${fold.width}px` }}><Text>一覧</Text></View>
			<View style={{ width: `${width - fold.x - fold.width}px` }}><Text>詳細</Text></View>
		</Row>
	);
}
```

| 項目 | 内容 |
|---|---|
| `x` / `y` / `width` / `height` | ウィンドウの左上を原点とする位置。折り目に幅がなければ `width` か `height` が 0 |
| `posture` | `"flat"` は平らに開いた状態、`"half-opened"` は途中まで開いて止まった状態 |
| `separating` | 折り目の両側を別の領域として扱うべきか。ヒンジがあるか、途中まで開いていると `true` |

- 開き具合や向きが変わると描き直されます。閉じて外側の画面に移ると `null` になります。
- 今のところ Android だけが値を渡します。端末のメーカーが折り目の情報を提供していなければ `null` です。
- 画面分割の間は `null` です。

[SafeAreaView](safe-area-view.md) ・ [API 一覧](../api/README.md)
