# KeyboardAvoidingView

キーボードの高さだけ下を空けて、下に置いた入力欄やボタンが隠れないようにする部品です。画面の下まで届く枠に使ってください。

```tsx
import { Input, KeyboardAvoidingView } from "ruvo";

export default function App() {
	return (
		<KeyboardAvoidingView style="height: 100%; justify-content: flex-end; padding: 16px">
			<Input placeholder="メッセージ" />
		</KeyboardAvoidingView>
	);
}
```

[View の props](view-text-button.md) に加えて、次の props を使えます。

## Props

### `behavior`

避け方です。`padding` は下を空けます。`position` は大きさを変えずに中身ごと上へ動かします。`height` は Ruvo では `padding` と同じ結果になります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"padding" \| "height" \| "position"` | `"padding"` | すべて |

### `enabled`

`false` は避けません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `keyboardVerticalOffset`

キーボードが出ている間、高さに足す長さです。画面の上端とこの枠の間にヘッダーがあるときに使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | 0 | すべて |

## React Native との違い

- `contentContainerStyle` はありません。中に `View` を置いて指定します。
- `padding` と `height` の余白は透明な枠で作るため、この要素自体の `border` は使えません。
- 切り欠きやホームバーも避けるときは [SafeAreaView](safe-area-view.md) を使います。下の辺はキーボードも避けるので、二重に使う必要はありません。
- キーボードの高さを届けない環境では何も足しません。値は `useViewport().keyboardHeight` でも読めます。
