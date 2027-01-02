# BottomTab

画面の下のタブを、`BottomTab.View` の中に `BottomTab.Item` を並べて作ります。切り替えと状態の管理は部品が行います。

```tsx
import { BottomTab, Text, View } from "ruvo";

/** ホームの内容。 */
function Home() {
	return <View><Text>ホームの内容</Text></View>;
}

export default function App() {
	return (
		<BottomTab.View options={{ appearance: "glass", tint: "#007aff" }}>
			<BottomTab.Item title="ホーム" component={Home} />
			<BottomTab.Item title="通知" options={{ badge: 3 }}>
				<Text>通知の内容</Text>
			</BottomTab.Item>
		</BottomTab.View>
	);
}
```

## 項目 (`BottomTab.Item`)

下の属性は、直接書くことも `options` にまとめることもできます。

| 属性 | 意味 |
|---|---|
| `name` | 項目を区別する値。省略すると `title` |
| `title` | 見出し |
| `icon`、`activeIcon`、`selectedIcon` | [アイコン](#アイコン)。`import` した画像、画像の URL、`<House />` のような部品、`({ selected }) => …` のいずれか |
| `badge` | 数か短い文字。`true` は数字のない点 |
| `role` | `"search"` は検索のタブ |
| `section` | 横のバーの区切りの見出し |
| `hidden` | バーに出さない |
| `disabled` | 押せなくする |
| `systemIcon`、`selectedSystemIcon` | SF Symbols の名前。iOS の OS のタブバー用 |
| `component`、子 | 選んだときに表示する内容 |

## アイコン

手元の画像も、npm のアイコン集も使えます。

`icon` は通常の絵柄、`activeIcon` は選択用の絵柄です。従来の `selectedIcon` も使えます。両方を同じ場所に書くと `selectedIcon` を優先します。

iOS 26 以降の標準バーでは、ガラスが未選択のタブを通るときにも選択用の絵柄を使えるよう、両方の絵柄を OS に渡します。Ruvo が描く下のバーでは、`appearance="glass"` のときに押している間だけ選択用の絵柄を先に表示します。どちらも、この表示だけで画面が切り替わったり `onChange` が呼ばれたりすることはありません。

```tsx
import { BottomTab, Text } from "ruvo";
import { House, Heart } from "lucide-react";
import avatar from "./avatar.png";

export default function App() {
	return (
		<BottomTab.View>
			<BottomTab.Item title="ホーム" icon={<House />} activeIcon={<House fill="currentColor" />}>
				<Text>ホーム</Text>
			</BottomTab.Item>
			<BottomTab.Item title="お気に入り" icon={({ selected }) => <Heart fill={selected ? "currentColor" : "none"} />}>
				<Text>お気に入り</Text>
			</BottomTab.Item>
			<BottomTab.Item title="自分" icon={avatar}>
				<Text>自分</Text>
			</BottomTab.Item>
		</BottomTab.View>
	);
}
```

- 画像は png、jpg、jpeg、webp、gif、svg を `import` するか、`https://` の URL を文字列で渡します。縦横の比を保って 24×24 の枠に収めます。
- npm のアイコンは `<House />` のように部品として渡します。対象のパッケージは [npm のアイコン](icon-libraries.md) を見てください。
- URL を変数や計算で作るときは、設定の [`remoteImages`](image.md#配布版での機能選択) を `true` にします。
- 大きさは `.ruvo-bottom-icon` の CSS で変えられます (Ruvo が描くバー)。

## 全体 (`BottomTab.View`)

| 属性 | 意味 |
|---|---|
| `options.appearance` | `"standard"` (省略時) か、浮かぶ半透明の `"glass"` |
| `options.tint` | 選んだタブの色 |
| `options.inactiveTint` | 選んでいないタブの色 |
| `options.labels` | `false` で見出しを隠す |
| `options.hidden` | バーを隠す |
| `safeArea` | 下の安全な領域の余白を入れるか。ほかのタブの中では自動で入れない。画面の途中に単独で置くときは `false` |
| `value`、`defaultValue`、`onChange` | 選んでいる項目を自分で扱う |
| `onReselect` | 選択中のタブをもう一度押したとき、`(name: string) => void` にその項目の `name` を渡す |
| `options.animation` | 切り替えた内容の出し方。`"none"` (省略時)、`"fade"`、`"shift"`、`Screen` の `animation` と同じ名前、CSS の `animation` |
| `options.animationDuration` | 出すのにかける時間 (ミリ秒) |

`onReselect` は `options` の外で `<BottomTab.View value={current} onChange={setCurrent} onReselect={handleReselect}>` のように指定します。iOS の標準バーと Ruvo が描くバーのどちらでも、再押下では `onChange` の代わりに `onReselect` を一度呼びます。初期表示、`value` の更新、再描画、アクセサリーからの `select` では呼びません。

`animation` と `animationDuration` は、内容を持つ項目の登場に使います。`BottomTab.Item` ごとに指定すると、その指定が優先します。

前の内容の退場は、アプリの CSS で `.ruvo-tab-leaving` を指定します。書き方は
[Tab](tab.md#前の内容の退場) と同じで、重ねる先は `.ruvo-bottom-tabs-content` です。
Router と使う場合も同じ CSS で直前の画面が退場します。重ねる位置は Router が決めます。

一度開いた内容は隠して残すので、切り替えても入力中の値などは消えません。`renderTab` と `renderBar` は [BottomTabs](bottom-tabs.md) と同じです。`Item` は `View` の直下に置きます。自分の部品で包むと項目になりません。

## 検索、バーの上の欄、横のバー

```tsx
import { BottomTab, Button, ScrollView, Text, useState } from "ruvo";

export default function App() {
	const [query, setQuery] = useState("");

	return (
		<BottomTab.View
			options={{
				appearance: "glass",
				layout: "adaptive",
				minimizeBehavior: "onScrollDown",
				minimizeStyle: "compact",
				accessory: ({ placement, select }) => (
					<Button onPress={() => select("player")}>
						{placement === "inline" ? "再生中" : "プレーヤーを開く"}
					</Button>
				),
				sidebarHeader: <Text>ライブラリ</Text>,
				sidebarFooter: ({ select }) => (
					<Button onPress={() => select("search")}>曲を探す</Button>
				),
				search: { value: query, placeholder: "検索", onChange: setQuery },
			}}
		>
			<BottomTab.Item title="ホーム" name="home">
				<ScrollView>
					{Array.from({ length: 100 }, (_, i) => <Text key={i}>{i + 1} 曲目</Text>)}
				</ScrollView>
			</BottomTab.Item>
			<BottomTab.Item title="再生" name="player">
				<Text>再生中の曲</Text>
			</BottomTab.Item>
			<BottomTab.Item title="検索" name="search" role="search">
				<Text>{query}</Text>
			</BottomTab.Item>
		</BottomTab.View>
	);
}
```

| `options` の属性 | 意味 |
|---|---|
| `accessory` | SwiftUI の `tabViewBottomAccessory` にあたる、タブバーの上に浮かぶガラスの欄。中身は自由に書ける。何も返さなければ欄を出さない。キーボードの表示中は隠す |
| `search` | `value`、`placeholder`、`onChange`、`onSubmit`。`role="search"` のタブを選んでいる間、OS の検索欄をバーの上に出す。結果はタブの内容に描く |
| `layout` | `"bottom"` (省略時)、左の縦のバー `"side"`、幅が 600 以上のときだけ横にする `"adaptive"` |
| `minimizeBehavior` | `"onScrollDown"` は下方向へのスクロールで縮小し、上へ戻すと展開する。`"onScrollUp"` はその逆。`"automatic"` (省略時) と `"never"` は縮小しない。下のバーで有効 |
| `minimizeStyle` | `"compact"` (省略時) は SwiftUI と同じく、選択中のタブと検索タブを丸いボタンにして残し、その間に `accessory` を置く。`"hide"` はバーを隠す |
| `sidebarHeader`、`sidebarFooter` | 左のバーの一覧の上と下に置く内容。タブと別に固定する |
| `renderSearch` | `(search, state) => 子` で検索欄全体を置き換える。`search` は指定した検索欄の設定 |
| `labels` | `"selected"` は選んだタブだけに見出しを出す |

`accessory`、`sidebarHeader`、`sidebarFooter` はそのまま表示する子か、`BottomAccessoryState` を受け取る関数を指定できます。`renderSearch` の第 2 引数でも同じ値を受け取れます。

| 値 | 用途 |
|---|---|
| `selected`、`select(name)` | 選択中の項目の名前と、別の項目を選ぶ関数。非表示や無効な項目は選べない |
| `placement`、`minimized` | バーの上では `"expanded"`、縮小して同じ行に並ぶときは `"inline"` (SwiftUI の `tabViewBottomAccessoryPlacement` と同じ名前)。`minimized` は縮小中かどうか |
| `searching`、`layout` | 検索タブを開いているかと、実際の配置 (`"bottom"` または `"side"`) |

iOS 18 以降の標準バーでは、`role="search"` のタブを OS の検索タブとして表示します。入力欄はバーの上に置きます。iOS 26 以降の標準バーでは、`accessory` の場所とガラスは SwiftUI の `tabViewBottomAccessory` が作り、中身を Ruvo がそこに描きます。縮小した行と横のバーは Ruvo が組み立てます。他の OS でも同じ指定を使えます。縮小した状態で今のタブを押すと、画面の履歴を変えずにバーを展開します。

## Router と使う

タブごとに画面の履歴が必要なときは、`name` を開始パスにして内容を書かず、`Router` を子に置きます。

```tsx
<BottomTab.View>
	<BottomTab.Item name="/" title="ホーム" />
	<BottomTab.Item name="/settings" title="設定" />
	<Router>
		<Screen path="/" component={Home} />
		<Screen path="/settings" component={Settings} />
	</Router>
</BottomTab.View>
```

リンク (`ruvo://…`) の画面は、表示中のタブに積まれます。ほかのタブへ移っても残り、そのタブに戻ると同じ画面が出ます。選んでいるタブをもう一度押すと最初の画面に戻ります。画面の履歴は次の起動でも復元するので、不要なら `<Router history={false}>` にします。

## iOS のタブバー

iOS では、`BottomTab` は OS のタブバー (SwiftUI の `TabView`) を使います。iOS 26 以降は Liquid Glass になります。書き方はほかの OS と同じです。

- `<Bell />` のようなアイコンや画像はそのまま OS のタブバーに出ます。黒や灰色の 1 色の絵柄は形だけを使い、色は OS が決めます。写真や色のある絵柄は元の色のまま出ます (`color` を指定したアイコンも同じです)。`systemIcon` (SF Symbols の名前) を書くと、そちらを優先します。SF Symbols は指定した名前の形のまま出るので、塗りの形にするときは `bell.fill` のように書きます。
- `appearance="glass"` は OS のタブバーを中身の上に重ねます。`appearance="standard"` と書くと、中身の下に置く平らなバーを Ruvo が描きます。OS のタブバーは iOS 26 以降いつもガラスになるためです。省略すると OS のタブバーを中身の下に置きます。
- バーの見た目をアプリの CSS で変えたいときは `native={false}` にして、Ruvo に描かせます。`renderTab` と `renderBar` を使うときも Ruvo が描きます。

Android、Web、デスクトップでは Ruvo が描きます。
