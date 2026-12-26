# Slider

範囲の中の値を選びます。値はアプリが持ちます。

```tsx
import { Slider, state } from "ruvo";

const volume = state(30);

<Slider aria-label="音量" value={volume.value} onChange={(next) => (volume.value = next)} />;
```

[View の props](view-text-button.md) も使えます。

## Props

### `disabled`

操作を止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `inverted`

右端を下限にします。左右の矢印キーも入れ替わります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `lowerLimit`

利用者が選べる下限。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `max`

上限。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `100` | すべて |

### `maximumTrackTintColor`

上限側の帯の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `maximumValue`

`max` と同じ。両方あれば `max` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `min`

下限。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | すべて |

### `minimumTrackTintColor`

下限側の帯の色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `minimumValue`

`min` と同じ。両方あれば `min` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `onChange`

値が変わるたびに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: number) => void` | なし | すべて |

### `onSlidingComplete`

操作の終わり。最後の値を受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: number) => void` | なし | すべて |

### `onSlidingStart`

押す、ドラッグする、キーで変える操作の始め。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: number) => void` | なし | すべて |

### `onValueChange`

`onChange` と同じ。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(value: number) => void` | なし | すべて |

### `step`

刻み。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `1` | すべて |

### `thumbTintColor`

つまみの色。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `upperLimit`

利用者が選べる上限。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `value`

今の値。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

## 操作

- 押す、ドラッグする、矢印キー、Home、End で値が変わります。支援技術の増減も届きます。
- スライダーの上の指のドラッグは、スクロールにしません。

## React Native との違い

`@react-native-community/slider` の `vertical`、`tapToSeek`、つまみや帯の画像、`step` ごとの目印はありません。押した位置へはいつも移ります。
