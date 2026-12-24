# 動画を再生する

`velix/video` の `Video` 部品は、同梱した mp4 か https の動画を、画面の中の要素の位置に表示します。iOS、Android、macOS、Web に対応します。再生は [音声](audio.md) と同じ仕組みを使い、映像は各 OS の再生表示を描画面の上に重ねます。

## 最小の例

```tsx
/** 同梱した動画を、音を消して繰り返し流す。 */
import { Button, View } from "velix";
import { Video } from "velix/video";
import type { MediaPlayer } from "velix/video";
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

## 属性

| 属性 | 意味 |
|---|---|
| `src` | import した mp4 か、https の URL。変えると開き直す |
| `autoPlay` | 準備ができたら再生する |
| `loop`、`muted` | 繰り返しと消音。変えるとすぐ反映する |
| `controls` | OS の再生操作を重ねる。今は Web だけが表示する |
| `fit` | `"contain"`（既定）、`"cover"`、`"fill"` |
| `onReady` | 再生の操作に使う `MediaPlayer` を受け取る。`play()`、`pause()`、`seek()`、`setVolume()` と、`status`、`position`、`duration` |
| `onPlay`、`onPause`、`onEnded`、`onError` | 状態の変化 |

ほかに `View` と同じ `style` と属性を使えます。既定の大きさは幅いっぱいで、縦横比は動画の大きさが分かるまで 16:9、分かった後はその比です。

## 注意

- 画面から外れたり、スクロールで隠れたり、後から描く固定の要素（Modal など）に重なったりした部分は表示しません。動画の上に Velix の要素を重ねて描くことはできません。
- 音を出す動画の自動再生は、ブラウザが利用者の操作まで断ることがあります。そのときは `onError` に `blocked` が届きます。`muted` にすると断られにくくなります。
- iOS と Android では、アプリが背面に移ると止まり、前面に戻ると再開します。
- `isVideoAvailable()` は、その環境で再生できるかを返します。Linux、Windows、headless は `false` です。
- 動画を使うアプリにだけ、再生の処理と Android の通信の権限が入ります。

確かめるスクリプトは `scripts/verify-video.ts` です。ビルド、テスト、再生の確認はまだ行っていません。
