# 画面の出し方

`ruvo/router` の `Screen` の `animation` に名前を1つ書くと、その画面の出し方が変わります。`Router` に指定すると全画面の既定になり、`Screen` の指定が優先します。`animationDuration` で時間（ミリ秒）も変えられます。

```tsx
<Router animation="push-right">
	<Screen path="/" component={Home} />
	<Screen path="/photo/:id" component={Photo} animation="zoom" animationDuration={400} />
	<Screen path="/menu" component={Menu} animation="slide-bottom" />
</Router>
```

名前の `left`、`right`、`top`、`bottom` は、新しい画面が現れる側です。`slide-right` なら右から入ります。

| 値 | 動き |
|---|---|
| `"default"` | 指定がないときの動き。右から滑り込む。モーダルは下から |
| `"none"` | 動かさない |
| `"fade"` | 薄く現れる |
| `"fade-left"` `"fade-right"` `"fade-top"` `"fade-bottom"` | その側から少し動きながら薄く現れる |
| `"slide-left"` `"slide-right"` `"slide-top"` `"slide-bottom"` | その側から画面全体が入り、前の画面の上に重なる |
| `"push-left"` `"push-right"` `"push-top"` `"push-bottom"` | その側から入り、前の画面を反対側へ押し出す |
| `"zoom"` / `"zoom-out"` | 小さい状態から広がる / 大きい状態から縮む |
| `"pop"` | 少し行き過ぎて弾むように広がる |
| `"flip"` / `"flip-up"` | 縦の軸 / 横の軸で回って現れる |
| `"rotate"` | 傾いた小さい状態から回りながら現れる |

`slide_from_right` や `fade_from_bottom` などの React Native の名前も、同じ動きとして使えます。

`ruvo/native-stack` では `options={{ animation: "fade" }}`、タブでは `animation` に同じ名前を指定します。タブは前の内容を押し出さないので、`push-*` は `slide-*` と同じ動きです。

## CSS で作る

表にない1語を指定すると、同じ名前のクラスが画面に付きます。動きはアプリの CSS に `@keyframes` で書きます。

```tsx
<Screen path="/photo" component={Photo} animation="lift" />
```

```css
.ruvo-screen-lift { animation: lift-in 0.3s ease-out; }
.ruvo-screen-lift.ruvo-leaving { animation: lift-out 0.25s ease-in forwards; }
.ruvo-screen-pushed-lift { animation: lift-under 0.3s ease-out forwards; }
.ruvo-screen-returned-lift { animation: lift-back 0.25s ease-out; }

@keyframes lift-in { from { opacity: 0; transform: translateY(40px) scale(0.96); } }
@keyframes lift-out { to { opacity: 0; transform: translateY(40px) scale(0.96); } }
@keyframes lift-under { to { transform: scale(0.94); } }
@keyframes lift-back { from { transform: scale(0.94); } }
```

| クラス | 付くとき |
|---|---|
| `.ruvo-screen-名前` | 新しい画面が現れる |
| `.ruvo-screen-名前.ruvo-leaving` | 戻って消える。書かないと、止まったまま消える |
| `.ruvo-screen-pushed-名前` | 追加するときの前の画面（省略可） |
| `.ruvo-screen-returned-名前` | 戻るときの前の画面（省略可） |

- 速さと緩急は CSS の指定が使われます。ただし、戻る画面と前の画面を残すのは 600ms までです。それより長い動きや、終わった直後に取り除きたい場合は `animationDuration` を指定します。指定した値は CSS の時間より優先します。
- 消える動きには、現れる動きと別の名前の `@keyframes` を使います。
- `push`、`reveal`、`left`、`right`、`top`、`bottom` は Ruvo が使うので、名前にできません。
- 空白を含む値（`"enter 150ms ease-out"`）は CSS の `animation` として画面に付けます。この場合、戻る画面は動かずに消えます。

## TS で作る

`screenAnimation` に途中の形を書きます。部品の外で一度だけ呼びます。

```tsx
import { Router, Screen, screenAnimation } from "ruvo/router";

const lift = screenAnimation({
	enter: { from: { opacity: 0, transform: "translateY(40px)" } },
	pushed: { to: { transform: "scale(0.94)" } },
	duration: 300,
	easing: "ease-out",
});

<Screen path="/photo" component={Photo} animation={lift} />;
```

`exit` を省略すると `enter` の逆、`returned` を省略すると `pushed` の逆になります。`"50%"` のような途中の位置も書けます。時間の既定は 300ms です。`ruvo/native-stack` からも `screenAnimation` を読み込めます。タブでは現れる動きだけを使います。

## 軽くするには

どの方法も、動きは Engine が描くときに計算するので、毎フレームの JavaScript はありません。`transform`、`opacity`、`translate`、`rotate`、`scale` は配置を計算し直さないので軽い動きです。`width`、`left`、`margin` などを動かすと毎フレーム配置を計算し直すので、避けてください。

重なりの扱いと指で戻る操作は[画面遷移](../api/router.md)を参照してください。
