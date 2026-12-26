# 動画を再生する

`ruvo/video` の `Video` 部品は、同梱した mp4 か https の動画を、画面の中の要素の位置に表示します。iOS、Android、macOS、Windows、Linux、Web に対応します。再生は [音声](audio.md) と同じ仕組みを使い、映像は各 OS の再生表示を描画面の上に重ねます。

## 最小の例

```tsx
/** 同梱した動画を、音を消して繰り返し流す。 */
import { Button, View } from "ruvo";
import { Video } from "ruvo/video";
import type { MediaPlayer } from "ruvo/video";
import clip from "./clip.mp4";

let player: MediaPlayer | undefined;

export default function App() {
	return (
		<View>
			<Video src={clip} autoPlay muted loop fit="cover" onReady={(next) => (player = next)} />
			<Button onPress={() => player?.pause()}>止める</Button>
		</View>
	);
}
```

## Props

[View の props](view.md) も使えます(子は置けません)。「すべて」は、動画に対応する iOS、Android、macOS、Windows、Linux、Web です。

### `autoPlay`

準備ができたら再生する。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `controls`

OS の再生操作を重ねる。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | Web |

### `fit`

枠への合わせ方。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"contain" \| "cover" \| "fill"` | "contain" | すべて |

### `loop`

繰り返す。変えるとすぐ反映する。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `muted`

消音。変えるとすぐ反映する。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | false | すべて |

### `onEnded`

最後まで再生した。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onError`

開けないか、再生を断られた。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(error: DeviceError) => void` | なし | すべて |

### `onLoad`

準備ができた。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: { duration, width, height }) => void` | なし | すべて |

### `onLoadStart`

開き始める。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onPause`

止まった。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onPlay`

再生を始めた。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onProgress`

再生の位置が変わった。毎秒 4 回ほど。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: { position, duration }) => void` | なし | すべて |

### `onReady`

再生の操作に使う `MediaPlayer` を受け取る。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(player: MediaPlayer) => void` | なし | すべて |

### `paused`

true で止め、false で再生する。`autoPlay` より優先する。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

### `rate`

再生の速さ。0.5〜2。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | 1 | すべて |

### `resizeMode`

React Native の書き方。`fit` があれば `fit` が勝つ。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"contain" \| "cover" \| "stretch"` | "contain" | すべて |

### `src`

import した mp4 か、https の URL。変えると開き直す。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 必須 | すべて |

### `volume`

音量。0〜1。iPhone と iPad のブラウザでは端末の音量だけが効く。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | 1 | すべて |

## React Native との違い

Video は React Native の本体にはありません。`react-native-video` の `repeat` は `loop` です。`poster`、全画面表示、字幕はありません。Camera は画面に置く部品ではなく `Camera.capture()` だけなので、props はありません。前後のカメラの指定と画質の指定はできません。

## 注意

- 画面から外れたり、スクロールで隠れたり、後から描く固定の要素（Modal など）に重なったりした部分は表示しません。動画の上に Ruvo の要素を重ねて描くことはできません。
- 音を出す動画の自動再生は、ブラウザが利用者の操作まで断ることがあります。そのときは `onError` に `blocked` が届きます。`muted` にすると断られにくくなります。
- iOS と Android では、アプリが背面に移ると止まり、前面に戻ると再開します。
- `isVideoAvailable()` は、その環境で再生できるかを返します。headless は `false` です。
- Windows は OS の Media Foundation で再生します。使える形式は OS に入っているものです。Media Foundation を含まない Windows N では、OS の「メディア機能パック」を入れるまで `isVideoAvailable()` が `false` になります。最小化しても再生を続けます。
- Linux は、OS に入っている GStreamer 1.0 で再生します。X11 と Wayland のどちらでも、動画の画面をアプリの描画面に写して重ねます。GStreamer と基本の部品（Ubuntu と Debian では `gstreamer1.0-plugins-base`）がなければ、`isVideoAvailable()` は `false` です。https の動画には `gstreamer1.0-plugins-good`、mp4 で一般的な H.264 には `gstreamer1.0-libav` なども必要です。デコーダーがなければ `onError` に `unavailable` が届きます。配るアプリの説明に、必要なパッケージを書いてください。
- Linux の映像は CPU で展開して写すので、大きな動画は処理が重くなります。
- 動画を使うアプリにだけ、再生の処理と Android の通信の権限が入ります。

確かめるスクリプトは `scripts/verify-video.ts` と、Windows と Linux の再生を調べる `scripts/verify-video-desktop.ts` です。Linux は、仮想の画面（X11 と Wayland）で合成した動画の再生、合わせ方、切り抜き、繰り返し、位置の移動、速さを確認しました。実機の音と https の動画は未確認です。Windows はコンパイルの確認だけを行い、再生と画面は未確認です。ほかの OS も、再生の確認はまだ行っていません。
