# KeyboardAvoidingView

キーボードの高さだけ下を空けて、下に置いた入力欄やボタンが隠れないようにします。画面の下まで届く枠に使ってください。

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

- 切り欠きやホームバーも避けるときは [SafeAreaView](safe-area-view.md) を使います。下の辺はキーボードも避けるので、二重に使う必要はありません。
- 下の余白は透明な枠で作るため、この要素自体の `border` は使えません。
- キーボードの高さを届けない環境では何も足しません。値は `useViewport().keyboardHeight` でも読めます。
- テスト・ビルド・画面での確認は行っていません。
