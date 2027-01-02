# Tab

画面の上 (または下) に置く普通のタブです。`Tab.View` の中に `Tab.Item` を並べます。

```tsx
import { Tab, Text } from "ruvo";

export default function App() {
	return (
		<Tab.View options={{ appearance: "underline" }}>
			<Tab.Item title="新着">
				<Text>新着の内容</Text>
			</Tab.Item>
			<Tab.Item title="人気">
				<Text>人気の内容</Text>
			</Tab.Item>
		</Tab.View>
	);
}
```

項目の属性 (`title`、`icon`、`badge`、`disabled`、`component` など) は [BottomTab](bottom-tab.md) と同じです。`value`、`defaultValue`、`onChange`、`animation`、`animationDuration` も同じように使えます。

| `options` | 意味 |
|---|---|
| `position` | `"top"` (省略時) か `"bottom"` |
| `appearance` | 下線の `"underline"` (省略時) か、丸く塗る `"pill"` |
| `scrollable` | 見出しが多いとき横にスクロールする |
| `tint` | 選んだ見出しの色 |

## 前の内容の退場

切り替える前の内容は、省略するとすぐに隠れます。アプリの CSS で `.ruvo-tab-leaving` を表示して
動きを指定すると、新しい内容に重ねて退場します。長さと待ち時間は CSS の指定どおりです。

```css
/* 退場する内容を、内容の欄の中に重ねる。 */
.ruvo-top-content {
	position: relative;
}

.ruvo-tab-pane.ruvo-tab-leaving {
	display: flex;
	animation: tab-out 0.2s ease-in forwards;
}

@keyframes tab-out {
	to {
		opacity: 0;
	}
}
```

`animation-duration` で時間、`animation-delay` で待ち時間を変えられます。`animation: none` か
指定なしなら、すぐに切り替わります。動きの後も見えないように `forwards` を付けてください。
退場中の内容は操作と読み上げを受けません。内容の状態は今までどおり残ります。
動きを減らす設定と、動きの終わりを通知できない古いホストでは、すぐに切り替わります。

見た目は CSS の `.ruvo-top-bar`、`.ruvo-top-tab`、`.ruvo-checked` で変えられます。左右のスワイプでの切り替えはありません。

## Router と使う

`Tab.Item` はすべて `name` に開始パスを書いて中身を空にし、`Router` を同じ階層に置きます。
`value` を省くと Router が選択を管理します。選択中の見出しをもう一度押すと、
そのタブの最初の画面まで戻ります。

```tsx
import { Tab, Text } from "ruvo";
import { Router, Screen } from "ruvo/router";

export default function App() {
	return (
		<Tab.View>
			<Tab.Item name="/" title="新着" />
			<Tab.Item name="/popular" title="人気" />
			<Router>
				<Screen path="/" component={() => <Text>新着の内容</Text>} />
				<Screen path="/popular" component={() => <Text>人気の内容</Text>} />
			</Router>
		</Tab.View>
	);
}
```

タブを切り替えると、直前に見ていた画面だけに上の `.ruvo-tab-pane.ruvo-tab-leaving` が
付きます。Router が重ねる位置を決めるので `.ruvo-top-content` の位置指定は省けます。
各タブの履歴と画面の状態は残ります。同じタブ内で進むときや戻るときは
[画面の動き](screen-animation.md) が使われます。

## Tabs からの書き換え

`Tabs` は非推奨です。`items` の 1 つずつを `Tab.Item` にし、内容はその子に書きます。`value` と `onChange` はそのまま使えます。

```tsx
import { Tab, Text, state } from "ruvo";

const tab = state("home");

export default function App() {
	return (
		<Tab.View value={tab.value} onChange={(next) => (tab.value = next)}>
			<Tab.Item name="home" title="ホーム">
				<Text>ホームの内容</Text>
			</Tab.Item>
			<Tab.Item name="settings" title="設定">
				<Text>設定の内容</Text>
			</Tab.Item>
		</Tab.View>
	);
}
```
