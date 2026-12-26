# BottomTabs

項目を子に並べて書く [BottomTab](bottom-tab.md) もあります。通常はそちらが簡単です。

画面の下にタブバーを置きます。iOS と Android では、それぞれの標準に似せた見た目になります。OS の部品(UITabBar など)は使わず、Ruvo が描きます。

```tsx
import { Text, View } from "ruvo";
import { BottomTabs } from "ruvo/bottom-tabs";
import { Router, Screen } from "ruvo/router";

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
- タブの開始パスへリンクや `router.push`、`router.replace` で移ると、画面を積まずにそのタブの最初の画面を選びます。
- `value` と `onChange` を BottomTabs に指定すると、Router を使わずに自分で切り替えられます。
- `icon` と `selectedIcon` には `import` した画像を、`badge` には数か短い文字を指定します。
- 下の余白(ホームバー)は自動で避けます。キーボードの表示中はバーを隠します。
- `appearance="glass"` で、中身の上に浮かぶ半透明のバーにします。省略すると `"standard"` です。値を変えればその場で切り替わります。
- 見た目はアプリの CSS で `.ruvo-bottom-bar`、`.ruvo-bottom-tab`、`.ruvo-checked` を指定して変えられます。

## ガラスのバーと中身の重なり

`appearance="glass"` と `NativeBottomTabs` では、中身がバーの後ろまで広がります。スクロールする中身の最後に `<View class="ruvo-bottom-spacer" />` を置くと、最後の項目が隠れません。ガラス風の表示は後ろを毎回ぼかすので、`standard` より描画が重くなります。

## 独自のバー

`renderTab` はタブ 1 つの中身を差し替えます。押下、選択の状態、読み上げは BottomTabs が持ちます。`renderBar` はバー全体を差し替えます。

```tsx
import { Button, Text, View } from "ruvo";
import { BottomTabs } from "ruvo/bottom-tabs";

<BottomTabs
	items={items}
	renderBar={(list, states) => (
		<View style="flex-direction: row; justify-content: center; gap: 8px; padding: 12px">
			{list.map((item, index) => (
				<Button key={item.value} onPress={states[index].press}>
					{states[index].selected ? `● ${item.label}` : item.label}
				</Button>
			))}
		</View>
	)}
>
	{content}
</BottomTabs>;
```

## iOS 標準のタブバー (Liquid Glass)

`ruvo/native-tabs` の `NativeBottomTabs` は、iOS の `UITabBar` を重ねます。iOS 26 以降は OS の Liquid Glass になります。属性は `BottomTabs` と同じで、`appearance`、`renderTab`、`renderBar` の代わりに `tint` (`#rrggbb`) を持ちます。

```tsx
import { NativeBottomTabs } from "ruvo/native-tabs";

<NativeBottomTabs items={[{ value: "/", label: "ホーム", systemIcon: "house" }]}>
	{content}
</NativeBottomTabs>;
```

- アイコンは SF Symbols の名前を `systemIcon` と `selectedSystemIcon` に指定します。`icon` の画像は使いません。
- OS のタブバーになるのは `ruvo build ios` の配布版だけです。`ruvo dev ios`、Android、Web、デスクトップでは、`appearance="glass"` の BottomTabs になります。`isNativeTabBarAvailable()` で分かります。
- OS の部品は描画面の上に重なります。Modal などの固定の要素が重なる間は隠れます。

テスト・ビルド・画面での確認は行っていません。
