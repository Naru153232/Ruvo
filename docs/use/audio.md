# 音声を再生する

`ruvo/device` の `Audio.load()` は、同梱した音声ファイルか https の音声を開き、再生、停止、位置と音量の変更をすべての対応環境で同じ形で行います。iOS、Android、macOS、Windows、Linux、Web に対応します。Linux では OS に GStreamer 1.0 が要ります（[必要なパッケージ](video.md#注意)）。

## 最小の例

```tsx
/** 同梱した効果音を、押したときに鳴らす。 */
import { Button, Text, View } from "ruvo";
import { Audio } from "ruvo/device";
import chime from "./chime.mp3";

// 部品の本体で開くと描画のたびに開くので、ファイルの直下で開く。
const sound = Audio.load(chime, { volume: 0.8 });

export default function App() {
	return (
		<View>
			<Button onPress={() => sound.play()}>鳴らす</Button>
			<Button onPress={() => sound.pause()}>止める</Button>
			<Text>{`${sound.status} ${sound.position.toFixed(1)} 秒`}</Text>
		</View>
	);
}
```

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `Audio.isAvailable()` | この環境で再生できるか |
| `Audio.load(src, { loop, volume, muted, rate })` | 準備を始めたプレーヤー。音は `play()` まで出ない |
| `play()`、`pause()`、`seek(秒)` | 再生、停止、位置の移動 |
| `loop`、`volume`、`muted`、`rate`（再生の速さ。0.5〜2） | 書き換えると、すぐに反映する |
| `status`、`position`、`duration`、`error` | 画面で読むと、変わったときに描き直す |
| `dispose()` | 止めて資源を手放す。使わなくなったら呼ぶ |

`status` は `loading`、`paused`、`playing`、`ended`、`failed` のどれかです。開けなかったときも例外にせず、`status` が `failed` に、`error` が理由になります。ブラウザが利用者の操作前の再生を断ったときは、`error` の `code` が `denied` になります。

## 使える音声

- `import` した `.mp3`、`.m4a`、`.aac`、`.wav` ファイルと、https の URL です。`http://` には設定の [`allowHttp`](network.md#http-で通信する) が必要です。
- iPhone と Android では、アプリが背面に移ると止まり、前面に戻ると続きから鳴ります。macOS、Windows、Linux、ブラウザは鳴らし続けます。
- 電話やほかのアプリの再生で止まったときは、自動では再開しません。

仕組みと制約は [028 音声と動画の再生](../decisions/media.md) にあります。
