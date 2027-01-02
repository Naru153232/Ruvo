# ContextMenu と MenuButton

子の上で右クリックか長押しをすると、その位置にメニューを開きます。項目を選ぶか、外側を押すか、Escape や戻る操作をすると閉じます。

```tsx
import { ContextMenu, Text } from "ruvo";

<ContextMenu
	title="買い物リスト"
	items={[
		{ label: "名前を変える", onPress: () => rename() },
		{ label: "削除", destructive: true, onPress: () => remove() },
	]}
>
	<Text>買い物リスト</Text>
</ContextMenu>;
```

iOS と Android の長押しでは、押した要素のプレビューが浮き上がってメニューが出ます。iOS は OS の標準のメニューです。

`mode="dropdown"` にすると、子を押すとメニューを開きます。プレビューは出しません。
iOS の通常のドロップダウンは、ボタンを隠さないよう Ruvo が配置します。
`placement` で優先する側を指定できます。

```tsx
import { Button, ContextMenu } from "ruvo";

<ContextMenu mode="dropdown" items={[{ label: "名前の順", onPress: () => {} }]}>
	<Button>並べ替え</Button>
</ContextMenu>;
```

`MenuButton` は、押すと OS のメニューを開くボタンです。対応していない環境では Ruvo が描きます。

```tsx
import { MenuButton } from "ruvo";

<MenuButton items={[{ label: "名前の順", checked: true, onPress: () => {} }]}>並べ替え</MenuButton>;
```

[View の props](view.md) も使えます。`MenuButton` は [Button の props](button.md) です。

## iOS でボタンから直接開く

ツールバーのボタンにメニューを付けるときは、`MenuButton` の `variant` を指定します。
文字のボタン自体に UIKit の標準メニューを付けるため、押したボタンからメニューへ切り替わる動きは OS が担当します。
iOS 26 以降は `bordered` と `prominent` がガラスになります。

```tsx
import { MenuButton, Toolbar } from "ruvo";

<Toolbar
	title="メモ"
	trailing={
		<MenuButton variant="bordered" items={items}>
			操作
		</MenuButton>
	}
>
	{content}
</Toolbar>;
```

ボタンを残したまま下に出す場合は `placement="bottom"` を指定してください。
OS のメニューは開く向きやアニメーションをアプリから指定できません。

## Props

### `items`

メニューの項目。`destructive` は赤い文字、`checked` は選択中の印です。

選択した行に表示した項目の `onPress` を呼びます。OS のメニューは開いた時点、Ruvo が描くメニューはその行を最後に描いた時点の処理を使います。`onPress` をメソッドとして書いた場合、`this` はその項目です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ label: string; onPress: () => void; disabled?: boolean; destructive?: boolean; checked?: boolean }[]` | なし | すべて |

### `mode`

`ContextMenu` だけ。`"dropdown"` は、押すと子を基準にメニューを開きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"context" \| "dropdown"` | `"context"` | すべて |

### `placement`

`mode="dropdown"` の `ContextMenu` と `MenuButton` の、メニューを出す位置です。
Ruvo が描く `"auto"` では、行数と見出しから高さを見積もり、ボタンの下に入れば下、入りきらなければ上下の広い側に開きます。
上下に一行も置けなければ、左右の余裕も調べます。
切り欠きやソフトウェアキーボードを避け、長い一覧はその範囲でスクロールできます。

`"top"`、`"bottom"`、`"left"`、`"right"` を指定すると、Ruvo がその側を優先して描きます。
一行分の高さやメニューの幅が足りないときは、ほかの側も使います。

```tsx
<MenuButton placement="top" items={items}>並べ替え</MenuButton>;
```

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"auto" \| "top" \| "bottom" \| "left" \| "right"` | `"auto"` | すべて |

### `native`

`false` で、OS のメニューがあっても Ruvo が描きます。
ドロップダウンを iOS の標準メニューにするには `native` を指定します。
このときは OS が位置を決めるため `placement` を省略できます。長押しの動きは変わりません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | iOS の `ContextMenu mode="dropdown"` は `false`、`MenuButton` を含むほかの組み合わせは `true` | すべて |

### iOS のメニューのアイコンと区切り

`icon` に import した SVG ファイルか SVG 本文の文字列を渡します。単色の絵として
UIKit が状態に応じた色を付けます。先頭以外の項目に `separatorBefore: true` を付けると、
その項目の前に標準の区切りを置きます。区切りは選択の番号に含みません。

```tsx
import add from "./add.svg";

<ContextMenu native mode="dropdown" items={[
    { label: "今週", checked: true, onPress: thisWeek },
    { label: "追加", icon: add, separatorBefore: true, onPress: create },
]}>
    <Text>項目を選択</Text>
</ContextMenu>
```

SVG は 1 件 16 KiB、合計 256 KiB までです。URL や端末上のファイルは開きません。
読めないアイコンの項目も文字で選べます。アイコン付きの `MenuButton` は押した時点で
同じ標準メニューを開きます。

### `variant`

`MenuButton` だけ。[SystemButton](system-button.md) と同じ種類の見た目を選べます。
`placement="auto"` のとき、対応する iOS で文字列か数値を子にすると、ボタンが直接メニューを開きます。
`native={false}` や向きを指定した場合、子に独自の要素を置いた場合は Ruvo がボタンを描きます。
省略すると従来のボタンです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"plain" \| "bordered" \| "prominent"` | 指定なし | すべて |

### `onClose`

閉じたときに呼びます。項目を選んだときは `onPress` の前です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onOpen`

メニューを開いたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onPreviewPress`

長押しで浮いたプレビュー自体を押すと、メニューが閉じた後に一度だけ呼びます。`onClose` が先に呼ばれます。項目の選択、外側のタップ、`preview={false}`、`mode="dropdown"` では呼びません。iOS の標準メニューと、iOS・Android で Ruvo が描くプレビューで使えます。

```tsx
<ContextMenu items={items} onPreviewPress={openDetails}>
	<View role="button" onPress={openDetails}><Text>詳細</Text></View>
</ContextMenu>
```

iOS で元の要素をそのまま見せるときは `preview` を省き、`ContextMenu` に要素と同じ `borderRadius` を指定します。`onPreviewPress` だけを付けても、元の要素の輪郭を使います。

### `preview`

`ContextMenu` だけ。iOS と Android の長押しで浮かせて見せる中身です。大きさや見た目は自由に作れます。省略すると、長押しした要素と同じものを同じ大きさで見せます。`false` を指定すると、プレビューを出さずに OS のメニューを開きます。

```tsx
<ContextMenu preview={<Image source={photo} />} items={items}>
	<Text>写真の名前</Text>
</ContextMenu>;
```

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child \| false` | 子 | iOS、Android |

### `title`

メニューの上に出す見出し。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## 開く操作

独自のメニューを作るときは、どの要素でも `onContextMenu` を使えます。`x` と `y` は開いた位置です。使ったら `event.preventDefault()` を呼びます。

| 環境 | 開く操作 |
|---|---|
| macOS、Windows、Linux、Web | 右クリック。macOS は Control を押しながらのクリックも同じ |
| iOS、Android | 長押し。Android は接続したマウスの右クリックも同じ |
| 物理キーボード | メニューのキーか Shift+F10。フォーカスした要素の中央に開く |

## 制限

- iOS 17.4 以降、macOS、Android、Windows では OS のメニューを開きます。Linux、Web と古い iOS では Ruvo が描きます。
- Android の長押しは、OS のメニューではなく Ruvo が描きます。
- iOS の長押しでは、開くときも元に戻るときも `ContextMenu` の `borderRadius` を使います。角丸のない要素が同じ大きさの子を一つだけ包む場合は、子の四隅に合わせます。
- iOS で `preview` を指定すると、その中身を画像にして OS のプレビューにします。中の OS の部品と動画は写りません。
- iOS の OS のメニューのプレビューは、要素の見えている部分を写したものです。開くのは OS の長押しと副ボタンで、物理キーボードのメニューのキーでは開きません。
- Ruvo が描くプレビューは子をもう一度描いたものです。子の中の状態は引き継がず、子に付けた `ref` は使わないでください。
- iPad に接続したマウスの右クリックは区別しません。長押しで開きます。
- Ruvo が描くメニューの面は、暗い配色では暗くなります。CSS で指定した色が優先します。
- Ruvo が描くメニューでは、矢印キーで項目を移動できません。Tab を使います。

## React Native との違い

React Native には同じ部品がありません。`ActionSheetIOS` にあたるのは [ActionSheet](feedback.md) です。
