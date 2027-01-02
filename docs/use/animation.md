# 動きを付ける

`Animated` で子を包むと、出るとき、消えるとき、表示している間の動きを付けられます。動きは Engine が描くときに計算するので、毎フレームの JavaScript はありません。

```tsx
import { Animated, Button, Text, View, state } from "ruvo";

/** ボタンで、お知らせを出し入れする。 */
export default function App() {
	const open = state(false);

	return (
		<View>
			<Button onPress={() => (open.value = !open.value)}>切り替え</Button>
			<Animated visible={open.value} animation="fade_from_bottom">
				<Text>保存しました</Text>
			</Animated>
		</View>
	);
}
```

| 属性 | 内容 |
|---|---|
| `visible` | `false` にすると、消える動きの後に取り除く。既定は `true` |
| `animation` | `fade` (既定)、`fade_from_top` `fade_from_bottom` `fade_from_left` `fade_from_right`、`slide_from_top` `slide_from_bottom` `slide_from_left` `slide_from_right`、`zoom`、`pop`、`flip`、`none` |
| `exit` | 消えるときだけ別の動きにする |
| `effect` | `pulse` `blink` `bounce` `shake` `swing` `spin` |
| `duration` | 1回の時間 (ミリ秒) |
| `delay` | 始まるまでの時間。順に出すときは `delay={index * 50}` |
| `repeat` | `effect` の回数。省略すると繰り返し続ける |
| `onDismiss` | 取り除いた後に呼ぶ |

```tsx
<Animated effect={failed.value ? "shake" : undefined} repeat={1}>
	<Input value={name.value} onChange={(next) => (name.value = next)} />
</Animated>
```

- 位置や色などを値で動かすときは、`animate` と `spring` を使います。
- `effect` を指定している間は、出る動きの代わりになります。両方を続けて見せるときは、`Animated` を重ねます。
- OS の「視差効果を減らす」が有効なときは動きを省き、`visible={false}` で子をすぐに取り除きます。退場中に設定を有効にした場合も、残り時間を待たずに `onDismiss` を呼びます。
- 軽くするため、動かすのは位置、大きさ、回転、透明度だけです。

## React Native 互換の `Animated`

`ruvo/rn-animated` の `Animated.timing` や `Animated.spring` は、`animate` と同じフレーム予約を使います。

- 値を見せていた部品がすべて消えると、その値の動きは止まり、`start` の callback に `finished: false` が届きます。`addListener` だけで受け取る値や、部品を作る前に動かし始めた値は止めません。
- OS の「視差効果を減らす」が有効なときは、`timing` と `spring` はすぐに終点になります。`loop` は 1 回で終わります。
- 画面が背面にある間は進みません。
- `spring` の `stiffness`、`damping`、`mass` が 0 以下なら例外になります。計算が数値でなくなった場合は終点で終わります。
