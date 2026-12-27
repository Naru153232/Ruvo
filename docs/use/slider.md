# Slider

範囲の中の値を選びます。値はアプリが持ちます。

```tsx
import { Slider, state } from "ruvo";

const volume = state(30);

<Slider aria-label="音量" value={volume.value} onChange={(next) => (volume.value = next)} />;
```

数値以外の候補は `values` で指定します。`value` と通知の引数は、候補の値そのものです。

```tsx
const size = state("M");

<Slider aria-label="サイズ" values={["S", "M", "L", "XL"]} value={size.value}
	onChange={(next) => (size.value = next)} />;
```

[View の props](view.md) も使えます。

横に引いている指は、外側の行のスワイプなどに取られません。引いている途中で無効にすると、そこで `onSlidingComplete` を呼びます。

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

### `native`

`false` で、OS の部品があっても Ruvo が描きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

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

今の値。`values` を指定したときは候補の1つです。一覧にない値は先頭として表示します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number`、`values` の要素 | なし | すべて |

### `values`

選べる候補。左から順に同じ間隔で並びます。指定すると `min` `max` `step` は使えません。`lowerLimit` と `upperLimit` は候補の値で指定し、通知の引数も候補の値になります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `readonly string[]`、`readonly number[]` | なし | すべて |

## OS の部品

| 部品 | iOS | macOS | Android | Windows | Linux、Web |
|---|---|---|---|---|---|
| `Slider` | `UISlider` | `NSSlider` | `SeekBar` | `msctls_trackbar32` | Ruvo が描く |

色を指定して OS の部品がその色に対応しないとき、`lowerLimit`、`upperLimit`、`inverted` を使うとき、`native={false}` のときは、Ruvo が描きます。実機では未確認です。

## 操作

- 押す、ドラッグする、矢印キー、Home、End で値が変わります。支援技術の増減も届きます。
- スライダーの向きに沿った指のドラッグは、スクロールにしません。横のスライダーの上から縦に引くと、後ろの一覧がスクロールします。
- iOS の `UISlider` は、帯を押すとその位置へ動きます。ドラッグはつまみの上から始めます。

## React Native との違い

`@react-native-community/slider` の `vertical`、`tapToSeek`、つまみや帯の画像、`step` ごとの目印はありません。帯を押した位置へはいつも移ります。
