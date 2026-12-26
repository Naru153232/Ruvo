# SVG

`.svg` のファイルを、ほかの画像と同じように表示します。拡大してもぼけません。

```tsx
import { Icon, Image } from "ruvo";
import chart from "./chart.svg";
import search from "./search.svg";

<Image src={chart} alt="月ごとの件数" />;
<Icon src={search} label="検索" />;
```

- 図形、パス、変形、不透明度、線、破線、線形と円形のグラデーション、四角形の `clipPath` に対応します。
- 大きさは SVG の `width` と `height`、なければ `viewBox` から決めます。
- 次の機能は省いて表示し、名前を警告に出します: 文字、埋め込んだ画像、`pattern`、`mask`、`filter`、`mix-blend-mode`、四角形以外の `clipPath`、`spreadMethod` の繰り返し、中心をずらした `radialGradient`。文字は、書き出すときにパスへ直してください。
- アニメーションとスクリプトは動きません。外部のファイルと URL は読みません。
- ファイルの `currentColor` は黒になります。要素の `color` は伝わりません。色を変えるアイコンには [npm のアイコン](icon-libraries.md) か、TSX に書いた `<svg>` を使います。
- 枠の比が違うときは、ブラウザと同じように、`viewBox` があれば中央に収め、なければ引き伸ばします。

## TSX に書いた `<svg>`

```tsx
<svg viewBox="0 0 320 512" style={{ width: 24, height: 24 }}>
	<path d="M10 10H310V502H10Z" style={{ fill: "oklch(70% 0.15 200)", opacity: 0.5 }} />
</svg>
```

- `preserveAspectRatio` に従って枠に合わせます。`viewBox` がなければ、拡大も縮小もせず左上から描きます。大きさの指定がなければ `viewBox` の大きさになります。
- 色には、CSS と同じ書き方と変数を使えます。読めない色は使わず、`style` なら警告を出します。
- 中の要素の `style` には、塗りと線、`opacity`、`transform` (`translate`、`rotate`、`scale`、`transform-origin` も)、`display`、`visibility`、図形の位置と大きさを書けます。変形の基準は `svg` の左上で、割合は `viewBox` に対する値です。`transform-box` は `view-box` だけに対応します。
- 中の要素には、CSS ファイルのクラスは効きません。
- 一番外側の `opacity` 属性は、枠線と背景に効きません。`style` に書いてください。

## react-native-svg との違い

要素は小文字（`<svg>`、`<path>`）で書きます。属性の名前は同じです。`Text`、`Image`、`Pattern`、`Filter` と、図形ごとのイベントはありません。

## 描き方の違い

- Web ではブラウザが描くため、省く機能はありません。

関連: [SVG の表示の判断](../decisions/svg.md)
