# MenuBar

デスクトップのメニューバーに、アプリのメニューを加えます。

```tsx
import { Text, View, state, useEffect } from "velix";
import { MenuBar } from "velix/device";

const count = state(0);

export default function App() {
	const isEmpty = count.value === 0;

	useEffect(() => MenuBar.apply([
		{
			title: "カウンター",
			items: [
				{ title: "増やす", key: "i", onSelect: () => { count.value++; } },
				"separator",
				{ title: "0に戻す", disabled: isEmpty, onSelect: () => { count.value = 0; } },
			],
		},
	]), [isEmpty]);

	return <View><Text>{count.value}</Text></View>;
}
```

`MenuBar.apply(menus)` は取り消す関数を返します。`useEffect` から返すと、部品が消えたときにメニューも消えます。

| メニューの項目 | 値 |
|---|---|
| `title` | 表示する名前。256 バイトまで |
| `beforeEdit` | `true` で「編集」より前に置く。省略すると「編集」の後に並べる |
| `items` | 選べる項目か、区切り線の `"separator"`。256 個まで |

| 選べる項目 | 値 |
|---|---|
| `title`、`onSelect` | 名前と、選んだときの処理 |
| `key` | Command と一緒に押す、英数字か記号の 1 文字。`shift` と `alt` を加えられる |
| `disabled`、`checked` | 選べなくする、選択中の印を付ける |

- 終了、編集、ウインドウの標準のメニューは、いつも表示します。置き換えることはできません。
- 複数の部品が指定したときは、最後のものだけを表示します。メニューは 32 個までです。
- `onSelect` の中では、ボタンを押したときと同じく、コピーなどの端末操作を呼べます。
- 同じキーは、アプリの `onKeyDown` が先に受け取ります。`preventDefault()` すると、項目は選ばれません。
- 型に合わない値は `DeviceError`(`invalid`)になります。
- 項目の中に、さらにメニューを入れることはできません。

## 対応状況

macOS だけが対応します。ほかの環境では `MenuBar.isAvailable()` が `false` で、指定を無視します。テスト・ビルド・画面での確認は行っていません。

[Window](window.md)
