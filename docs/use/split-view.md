# SplitView

一覧、内容、詳細、調査の欄を持つ画面です (SwiftUI の NavigationSplitView)。どの OS でも Ruvo が描きます。

```tsx
import { Button, SplitView, Text, state } from "ruvo";

const column = state<"sidebar" | "content" | "detail" | "inspector">("sidebar");

export default function App() {
	return (
		<SplitView
			resizable
			column={column.value}
			onColumnChange={(next) => (column.value = next)}
			sidebar={<Button title="受信箱" onPress={() => (column.value = "content")} />}
			content={<Button title="手紙を開く" onPress={() => (column.value = "detail")} />}
			detail={<Text>本文</Text>}
		/>
	);
}
```

広い画面では欄を並べます。`breakpoint` より狭いと `column` の欄だけを出し、戻るボタン、Escape、OS の戻る操作で前の欄を知らせます。欄の幅の合計が大きいときは縮め、調査の欄が入らない幅では出しません。高さは親で決めます。[View の props](view.md) も使えます。

## Props

### `sidebar`

左の欄。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `content`

内容の欄。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `detail`

詳細の欄。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `inspector`

右の調査の欄。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `inspectorVisible`

広い画面で調査の欄を出すか。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `column`

狭い画面で出す欄。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `SplitColumn` | なし | すべて |

### `onColumnChange`

戻る操作で呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(column: SplitColumn) => void` | なし | すべて |

### `breakpoint`

この幅(px)より狭いと 1 欄ずつ出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `700` | すべて |

### `resizable`

境目を引くか、矢印キーで幅を変えられます。幅は 160 から 480 です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `widths`

欄の幅。省略した欄は部品が持ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ sidebar?, content?, inspector? }` | 240、300、260 | すべて |

### `onWidthsChange`

利用者が幅を変えると呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(widths: SplitWidths) => void` | なし | すべて |
