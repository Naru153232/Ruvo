# Progress と Spinner

`Progress` は終わった割合を棒で示し、`Spinner` は終わりの分からない処理中を示します。どちらも `aria-label` で内容を伝えてください。

```tsx
import { Progress, Spinner } from "ruvo";

<Progress value={3} max={10} aria-label="送信" />;
<Spinner size="large" aria-label="読み込み中" />;
```

[View の props](view.md) も使えます。

## Props

### `variant`

`circular` は割合を円で示します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"linear" \| "circular"` | `"linear"` | すべて |

### `animating`

`Spinner` だけ。`false` で止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `color`

棒(`Spinner` は回る12本の短い棒)の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `hidesWhenStopped`

`Spinner` だけ。止めている間は隠します。場所は空けたままです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `indeterminate`

`Progress` だけ。割合を示さず、棒を流し続けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `max`

`Progress` だけ。正の数でないときも 1 です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `native`

`false` で、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `progress`

`Progress` だけ。0 から 1 の割合。`value` がないときに使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | すべて |

### `size`

`Spinner` だけ。`"small"` は 24px、`"large"` は 36px、数値は px。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"small" \| "large" \| number` | `"small"` | すべて |

### `trackColor`

`Progress` だけ。下の帯の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `value`

`Progress` だけ。0 から `max` の値。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

## OS の部品

| 部品 | iOS | macOS | Android | Windows | Linux、Web |
|---|---|---|---|---|---|
| `Progress` | `UIProgressView` | `NSProgressIndicator` | `ProgressBar` | `msctls_progress32` | Ruvo が描く |
| `Spinner` | `UIActivityIndicatorView` | `NSProgressIndicator` | Ruvo が描く | Ruvo が描く | Ruvo が描く |

色を指定して OS の部品がその色に対応しないときと、`native={false}` のときは、Ruvo が描きます。実機では未確認です。

## React Native との違い

- `Spinner` は `ActivityIndicator` にあたります。OS の部品がない環境でも、同じ12本の棒を Ruvo が描きます。`variant="circular"` の `Progress` も、割合が分からない間は同じ棒を回します。
- `hidesWhenStopped` はすべての OS で効きます。
- `Spinner` の `size` は大きさです。ほかの部品のような文字の大きさではありません。
