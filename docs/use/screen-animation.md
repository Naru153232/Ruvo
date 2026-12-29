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

上の名前以外は、アプリの CSS の `animation` として扱います。重なりの扱いと指で戻る操作は[画面遷移](../api/router.md)を参照してください。
