# 動きのセンサーと歩数を使う (iOS)

`velix/motion` の `Motion.watch` でセンサーの値を受け取り、戻り値の関数で止めます。

```tsx
import { Text, View, state, useEffect } from "velix";
import { Motion } from "velix/motion";

/** 端末の傾きを表示する。画面を閉じたら止める。 */
export default function App() {
	const tilt = state("0");

	useEffect(() => Motion.watch("deviceMotion", (value) => {
		tilt.value = (value.attitude.pitch * 180 / Math.PI).toFixed(0);
	}, { interval: 100 }), []);

	return <View><Text>{tilt.value}°</Text></View>;
}
```

| センサー | 値 |
|---|---|
| `accelerometer` | `{ x, y, z }` (G) |
| `gyroscope` | `{ x, y, z }` (ラジアン毎秒) |
| `magnetometer` | `{ x, y, z }` (マイクロテスラ) |
| `deviceMotion` | 姿勢、重力、利用者の加速度、回転、方位 |
| `altimeter` | `{ relativeAltitude, pressure }` (メートル、キロパスカル) |
| `pedometer` | 歩数、距離、上り下りした階数 (`from` から数える) |

- `interval` は 10 から 1000 ミリ秒 (既定 100)。気圧と歩数は OS の間隔で届きます。
- `availability()` でセンサーの有無、`pedometer(start, end)` で過去 7 日以内の歩数、`stopAll()` で全停止。
- 歩数と気圧は「モーションとフィットネス」の許可が要ります。拒否されると `onError("denied")` が呼ばれます。
