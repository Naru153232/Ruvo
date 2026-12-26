# 引いて更新(RefreshView)

```tsx
import { RefreshView, Text, View, state } from "ruvo";

const loading = state(false);
const count = state(0);

/** 読み直す。 */
async function reload() {
	loading.value = true;
	count.value += 1;
	loading.value = false;
}

export default function App() {
	return (
		<View>
			<RefreshView refreshing={loading.value} onRefresh={() => void reload()}>
				<Text>{count.value} 回更新</Text>
			</RefreshView>
		</View>
	);
}
```

上端より下へ引いて離すと `onRefresh` が届きます。

[ScrollView](scroll-view.md) のスクロールの props も使えます。中身が収まっていても引けます。

## Props

### `enabled`

`false` にすると、引いても更新しません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | iOS、Android、macOS |

### `onRefresh`

引いて離したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | 必須 | iOS、Android、macOS |

### `progressBackgroundColor`

進行中の表示の背景色です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | iOS、Android、macOS |

### `progressViewOffset`

進行中の表示を下げる長さ(px)です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | iOS、Android、macOS |

### `refreshing`

更新中かどうかです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | 必須 | iOS、Android、macOS |

### `size`

進行中の表示の大きさです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"small" \| "default" \| "large"` | `"default"` | iOS、Android、macOS |

### `tintColor / colors`

進行中の表示の色です。`colors` は最初の色を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` / `string[]` | 青 | iOS、Android、macOS |

### `title / titleColor`

進行中の表示の下の文字と、その色です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | iOS、Android、macOS |

## 制限

- 端より先へ引ける環境(iOS、macOS、Android)だけで届きます。Web と「動きを減らす」設定では届かないので、更新ボタンも用意してください。
