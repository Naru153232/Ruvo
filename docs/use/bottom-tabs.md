# BottomTabs

画面の下にタブバーを置きます。iOS と Android では、それぞれの標準に似せた見た目になります。OS の部品(UITabBar など)は使わず、Velix が描きます。

```tsx
import { Text, View } from "velix";
import { BottomTabs } from "velix/bottom-tabs";
import { Router, Screen } from "velix/router";

/** ホーム画面。 */
function Home() {
	return <View><Text>ホーム</Text></View>;
}

/** 設定画面。 */
function Settings() {
	return <View><Text>設定</Text></View>;
}

export default function App() {
	return (
		<BottomTabs items={[{ value: "/", label: "ホーム" }, { value: "/settings", label: "設定" }]}>
			<Router>
				<Screen path="/" component={Home} />
				<Screen path="/settings" component={Settings} />
			</Router>
		</BottomTabs>
	);
}
```

- `value` はタブの最初の画面のパスです。タブごとに画面の履歴を持ちます。
- 選んでいるタブをもう一度押すと、そのタブの最初の画面に戻ります。
- `value` と `onChange` を BottomTabs に指定すると、Router を使わずに自分で切り替えられます。
- `icon` と `selectedIcon` には `import` した画像を、`badge` には数か短い文字を指定します。
- 下の余白(ホームバー)は自動で避けます。キーボードの表示中はバーを隠します。
- 見た目はアプリの CSS で `.velix-bottom-bar`、`.velix-bottom-tab`、`.velix-checked` を指定して変えられます。

テスト・ビルド・画面での確認は行っていません。
