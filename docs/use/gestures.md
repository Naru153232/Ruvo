# 拡大と回転、ペン

## 拡大と回転

2本の指か、macOS のトラックパッドで拡大と回転をすると、次の通知が届きます。

```tsx
import { View } from "velix";

<View
	onGestureStart={(event) => event.preventDefault()}
	onGestureChange={(event) => setZoom(event.scale)}
	onGestureEnd={() => save()}
/>;
```

| 値 | 意味 |
|---|---|
| `scale` | 始めたときを 1 とする倍率 |
| `rotation` | 始めたときからの角度。時計回りの度 |
| `x`、`y` | 操作の中央 |

`onGestureStart` で `preventDefault()` を呼んだときだけ、2本の指をスクロールや押す操作から切り離します。呼ばなければ、今までどおりスクロールします。指の操作は、全環境で共通の Engine が指の位置から計算します。

## ペンの筆圧と傾き

`onPointerDown` などの `PointerEvent` に、`pressure`(0 から 1)、`tiltX`、`tiltY`(度)が入ります。ペン以外では 0 です。

| 環境 | 読み取る値 |
|---|---|
| iOS、iPadOS | Apple Pencil の筆圧と傾き |
| Android | スタイラスの筆圧と傾き |
| macOS | ペンタブレットの筆圧と傾き |
| Web | Pointer Events の値 |

## 制限

- 2本の指が別々の要素に触れたときは、共通の祖先に届きます。
- iPad に接続したトラックパッドの拡大と回転は、まだ受け取りません。
- テストと画面での確認は行っていません。
