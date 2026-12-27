# macOS だけの機能

`ruvo/mac-os` は macOS でだけ使えます。ほかの環境では `MacOS.isAvailable()` が `false` で、呼び出しは `unavailable` になります。`ruvo dev macos` でも使えます。

```tsx
import { Text, View, state, useEffect } from "ruvo";
import { MacOS } from "ruvo/mac-os";

export default function App() {
	const chosen = state("一覧");

	useEffect(() => {
		if (!MacOS.isAvailable()) {
			return;
		}

		void MacOS.setToolbar({
			items: [
				{ id: "add", label: "追加", symbol: "plus" },
				{ type: "segments", id: "view", label: "表示", options: ["一覧", "格子"], selected: 0 },
				"flexibleSpace",
				{ type: "search", id: "find", placeholder: "検索" },
			],
		});

		return MacOS.onToolbarPress(({ id, index }) => {
			chosen.value = id === "view" ? ["一覧", "格子"][index ?? 0]! : id;
		});
	}, []);

	return (
		<View>
			<Text>{chosen.value}</Text>
		</View>
	);
}
```

## ツールバー

| 項目 | 内容 |
|---|---|
| `{ id, label, symbol }` | ボタン。`symbol` は SF Symbols の名前。なければ `label` を中に出す |
| `{ type: "segments", id, options, selected }` | 横に並べた選択肢 |
| `{ type: "search", id, placeholder }` | 検索欄 |
| `"space"` / `"flexibleSpace"` | 決まった幅 / 余った幅を空ける |

どの項目にも `tooltip` と `disabled` を付けられます。`labels: true` で絵柄の下に名前も出します。`setToolbar(null)` で外します。押した項目は `onToolbarPress`、検索欄の文字は `onToolbarSearch` に届きます。内容を変えるときは、全体をもう一度渡します。検索欄に入れた文字は、そのときに消えます。

## メニューバーの項目

```ts
await MacOS.setMenuBarItem({ symbol: "bolt.fill", tooltip: "Ruvo", items: [{ id: "quit", title: "終了" }] });
await MacOS.setKeepRunning(true);
MacOS.onMenuBarSelect((id) => { if (id === "quit") void MacOS.quit(); });
```

`setKeepRunning(true)` にすると、閉じるボタンを押しても終了せず、メニューバーに残ります。Dock のアイコンを押すか `showWindow()` で戻ります。`items` を省くと、項目を押したときにウィンドウが前に出て、`onMenuBarPress` に届きます。`removeMenuBarItem()` で消すと、`setKeepRunning` も解除します。

アプリのメニュー (「ファイル」など) は、ほかの OS でも使える [`ruvo/menu`](menu-bar.md) で加えます。

## Dock、パネル、印刷

| 呼び出し | 内容 |
|---|---|
| `setBadge("3")` | Dock のアイコンの印。`null` で消す |
| `setProgress(0.5)` | Dock のアイコンに重ねる進み具合。`null` で消す |
| `setDockMenu(items)` / `onDockMenuSelect` | Dock のアイコンの右クリックに出る項目 |
| `requestAttention({ critical: true })` | Dock のアイコンを跳ねさせる |
| `accentColor()` / `onAccentColorChange` | アクセントカラー (`#rrggbb`) |
| `showColors({ color })` / `onColorChange` | OS の色のパネル |
| `showFonts({ family, size })` / `onFontChange` | OS の書体のパネル |
| `showAbout()` | アプリの名前と版の画面 |
| `print()` | 表示中の画面を1枚に収めて印刷する |

## 制限

- SF Symbols の名前が正しくないと `invalid` になります。
- `print()` が印刷するのは見えている範囲です。動画と OS の部品は写りません。
- 型検査だけを行い、macOS の画面では確認していません。
