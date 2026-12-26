# Tabs

項目ごとに内容を書くタブは [Tab](tab.md) を使います。

見出しを押して、表示する内容を切り替えます。選んでいる値はアプリが持ち、その内容を子に渡します。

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

画面の移動と履歴が必要な場合は [Router](../api/router.md) を使います。

## キーボード

タブにフォーカスがあるとき、矢印キーで隣のタブを選び、`Home` と `End` で端へ移ります。`Radio` も同じで、まとめる範囲は `role="radiogroup"` を付けた要素です。指定がなければ親の中を移ります。
