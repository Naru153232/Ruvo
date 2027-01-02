# BottomTabs

項目を子に並べて書く [BottomTab](bottom-tab.md) もあります。通常はそちらが簡単です。

[検索、アクセサリ、スクロール時の縮小、サイドバー](bottom-tab.md#検索バーの上の欄横のバー)も使えます。`BottomTabs` では `options` で包まず、`accessory`、`search`、`renderSearch`、`minimizeBehavior`、`minimizeStyle`、`layout`、`sidebarHeader`、`sidebarFooter` を直接渡します。`select` に渡すのは `items` の `value` です。

画面の下にタブバーを置きます。iOS では OS のタブバー (SwiftUI の `TabView`) を使い、ほかの環境では Ruvo がそれぞれの標準に似せて描きます。`native={false}` で iOS も Ruvo が描きます。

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
- 切り替え前の画面の退場は、[Tab と同じ CSS](tab.md#前の内容の退場) で指定できます。
- タブの開始パスへリンクや `router.push`、`router.replace` で移ると、画面を積まずにそのタブの最初の画面を選びます。
- `onReselect` を指定すると、選択中のタブを押したときは `onChange` の代わりに `onReselect` にその項目の `value` を渡します。省略すると従来どおり `onChange` に渡します。縮小中の再押下ではバーを展開し、Router の履歴を保ちます。
- `value` と `onChange` を BottomTabs に指定すると、Router を使わずに自分で切り替えられます。
- `icon` と `activeIcon` (別名 `selectedIcon`) には `import` した画像、画像の URL、npm のアイコンの部品 (`<House />`) を指定します。ガラスが重なるときの表示は [BottomTab のアイコン](bottom-tab.md#アイコン) を見てください。`badge` には数か短い文字を指定します。
- 下の余白(ホームバー)は自動で避けます。キーボードの表示中はバーを隠します。
- `appearance="glass"` で、中身の上に浮かぶ半透明のバーにします。省略すると `"standard"` です。値を変えればその場で切り替わります。iOS で `appearance="standard"` と書くと、OS のタブバーではなく Ruvo が平らなバーを描きます。
- Ruvo が描くバーの見た目は、アプリの CSS で `.ruvo-bottom-bar`、`.ruvo-bottom-tab`、`.ruvo-checked` を指定して変えられます。

## ガラスのバーと中身の重なり

`appearance="glass"` では、中身がバーの後ろまで広がります。スクロールする中身の最後に `<View class="ruvo-bottom-spacer" />` を置くと、最後の項目が隠れません。ガラス風の表示は後ろを毎回ぼかすので、`standard` より描画が重くなります。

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

iOS の `BottomTabs` は、SwiftUI の `TabView` のタブバーです。iOS 26 以降は OS の Liquid Glass になります。`icon` の SVG や画像は形だけが使われ、色は `tint` (選んだタブ) と `inactiveTint` (選んでいないタブ) に `#rrggbb` で指定します。`systemIcon` と `selectedSystemIcon` に SF Symbols の名前を書くと、`icon` より優先します。SF Symbols は指定した名前の形のまま出るので、塗りの形にするときは `bell.fill` のように書きます。

OS のタブバーが使えるかは、`ruvo/native-tabs` の `isNativeTabBarAvailable()` で分かります。OS の部品は描画面の上に重なるので、Modal などの固定の要素が重なる間は隠れます。

> **非推奨:** `ruvo/native-tabs` の `NativeBottomTabs` と `NativeBottomTab` は次の版で削除します。使うと警告が出ます。`BottomTabs` か `BottomTab.View` に `appearance="glass"` を指定してください。
