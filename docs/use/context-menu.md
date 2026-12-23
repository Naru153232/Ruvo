# ContextMenu

子の上で右クリックか長押しをすると、その位置にメニューを開きます。項目を選ぶか、外側を押すか、Escape や戻る操作をすると閉じます。

```tsx
import { ContextMenu, Text } from "velix";

<ContextMenu
	items={[
		{ label: "名前を変える", onPress: () => rename() },
		{ label: "削除", destructive: true, onPress: () => remove() },
	]}
>
	<Text>買い物リスト</Text>
</ContextMenu>;
```

独自のメニューを作るときは、どの要素でも `onContextMenu` を使えます。`x` と `y` は開いた位置です。使ったら `event.preventDefault()` を呼びます。

| 環境 | 開く操作 |
|---|---|
| macOS、Windows、Linux、Web | 右クリック。macOS は Control を押しながらのクリックも同じ |
| iOS、Android | 長押し。Android は接続したマウスの右クリックも同じ |
| 物理キーボード | メニューのキーか Shift+F10。フォーカスした要素の中央に開く |

## 制限

- メニューは Velix が描きます。OS の標準のメニューとは見た目が違います。
- iPad に接続したマウスの右クリックは区別しません。長押しで開きます。
- 矢印キーでは項目を移動できません。Tab を使います。
- テストと画面での確認は行っていません。
