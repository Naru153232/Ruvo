# Tabs

> **非推奨:** `Tabs` は次の版で削除します。使うと警告が出ます。動きは変わりません。代わりに [Tab](tab.md) の `Tab.View` と `Tab.Item` を使ってください。

`Tabs` は見出しを押して内容を切り替えます。選んでいる値はアプリが持ち、その内容を子に渡します。

```tsx
import { Tabs, Text, state } from "ruvo";

const tab = state("home");

<Tabs
	items={[
		{ value: "home", label: "ホーム" },
		{ value: "settings", label: "設定" },
	]}
	value={tab.value}
	onChange={(next) => (tab.value = next)}
>
	<Text>{tab.value}</Text>
</Tabs>;
```

[View の props](view.md) も使えます。

## Props

### `activeTabStyle`

選んでいる見出しに、`tabStyle` の後で足すスタイル。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Style` | なし | すべて |

### `items`

見出し。`disabled` の見出しは押せません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ value: string; label: string; disabled?: boolean }[]` | なし | すべて |

### `onChange`

選ぶと呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `onValueChange`

`onChange` と同じ。両方を指定すると両方を呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: string) => void` | なし | すべて |

### `tabStyle`

見出しすべてに足すスタイル。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Style` | なし | すべて |

### `value`

今の値。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

## キーボード

タブにフォーカスがあるとき、矢印キーで隣のタブを選び、`Home` と `End` で端へ移ります。`Radio` も同じで、まとめる範囲は `role="radiogroup"` を付けた要素です。指定がなければ親の中を移ります。

画面の移動と履歴が必要な場合は [Router](../api/router.md) を使います。

## React Native との違い

React Native には同じ部品がありません。
