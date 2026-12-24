# SVG

`.svg` のファイルを、ほかの画像と同じように表示します。拡大してもぼけません。

```tsx
import { Icon, Image } from "velix";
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
- Web ではブラウザが描くため、省く機能はありません。

関連: [SVG の表示の判断](../decisions/svg.md)
