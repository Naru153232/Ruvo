# Skeleton

内容が出る前に、同じ形の面を点滅させて示します。読み上げの対象外なので、読み込み中と伝える必要がある場面では `Spinner` に `aria-label` を付けます。

```tsx
import { Skeleton } from "ruvo";

<Skeleton lines={3} />;
<Skeleton width={48} height={48} radius={24} />;
```

[View の props](view-text-button.md) も使えます。

## Props

### `animated`

`false` で点滅を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `color`

面の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `height`

1本の高さ。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| string` | `16` | すべて |

### `lines`

文字の行のように並べる本数。最後は短くします。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `radius`

角の丸み(px)。丸は大きさの半分。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `width`

横幅。数値は px。省略すると親の幅。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| string` | なし | すべて |

## React Native との違い

React Native には同じ部品がありません。`Suspense` の `fallback` にも使えます([Suspense](suspense.md))。
