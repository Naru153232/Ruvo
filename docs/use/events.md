# 端末のイベントを受け取る

`velix/events` の `Device.on` で、OS が知らせる値を同じ形で受け取ります。戻り値の関数で止めます。

```tsx
import { Text, View } from "velix";
import { useDeviceEvent, useDeviceValue } from "velix/events";

export default function App() {
	const tilt = useDeviceValue("tilt", { roll: 0, pitch: 0, yaw: 0 });
	const orientation = useDeviceValue("orientation", "portrait");

	useDeviceEvent("shake", () => console.log("振られた"));

	return <View><Text>{orientation} {(tilt.pitch * 180 / Math.PI).toFixed(0)}°</Text></View>;
}
```

| 呼び出し | 内容 |
|---|---|
| `Device.on(name, listener, { interval, onError })` | 受け取り始める |
| `useDeviceEvent(name, listener, options)` | 画面に出ている間だけ受け取る |
| `useDeviceValue(name, initial, options)` | 最後の値を state として返す |
| `Device.supported(name)` | この OS で受け取れる見込みがあるか |
| `Device.requestPermission()` | iOS の Safari の動きの許可。押下の中で呼ぶ |

## 名前と対応

| 名前 | 値 | 使える環境 |
|---|---|---|
| `orientation` `resize` `safeArea` `fold` `colorScheme` `textSize` `reducedMotion` `highContrast` `keyboard` | 画面と表示の設定 | 全部 (OS が知らせない値は変わりません) |
| `appState` `memoryWarning` `keydown` `keyup` | アプリの状態とキー | 全部 (メモリ警告はモバイル) |
| `tilt` `motion` `accelerometer` `gyroscope` `shake` `heading` | 動きと向き | iOS、Android、Web |
| `magnetometer` `barometer` `steps` | 磁気、気圧、歩数 | iOS、Android |
| `battery` `connectivity` | 電池、通信 | iOS、Android、macOS、Windows、Linux、Web |
| `power` | 省電力と温度 | iOS、Android、macOS、Windows、Linux |
| `brightness` `headphones` `screenshot` `volume` `proximity` | 明るさ、イヤホン、画面の撮影、音量、近接 | iOS、Android |
| `light` | 周りの明るさ (ルクス) | Android |

- 端末にセンサーや OS の版が足りないときは `onError` に理由が届きます。
- `velix/events` を import すると、動きと端末の状態の機能がアプリに入ります。歩数と気圧には許可が要ります。
- iOS の `velix dev ios` の開発用アプリではセンサーと端末の状態は使えません。`velix build ios` で使います。
- 加速度の符号は iOS と Android でそろえています。Web はブラウザによって異なります。
- `proximity` は iPhone では近づくと画面が消えます。`volume` の Android と iOS の値は再生の音量です。
- macOS の `velix dev macos` の開発用アプリでは端末の状態は使えません。`velix build macos` で使います。
- ビルド、テスト、画面や実機での確認はまだしていません。
