# CSSの対応状況

[共通エンジン](rust-engine.md) が解釈する CSS の一覧です。構文エラーはコンパイル時に検出し、未対応の宣言、値、セレクターにはエンジンから警告を出します。`ruvo check`、`lint`、`build`、`dev` などの CLI も同じ判定の警告をファイル名と行番号付きで表示します（`var()` を含む値と `style` 属性は実行中の警告だけです）。
Web でも同じエンジンがスタイルを計算します。利用可能なフォント、文字の計測、解像度には環境差があります。

## セレクターとルール

| 状態 | 内容 |
|---|---|
| 対応 | 要素、`.class`、`#id`、`*`、`[name]`、`[name="value"]`、子孫、`>`、`+`、`~`、一覧、入れ子(`&`。`text:hover { … }` のように要素名から始めてもよい) |
| 対応 | `:hover` `:active` `:focus` `:focus-visible` `:focus-within` `:disabled` `:checked` `:root` |
| 対応 | `:first-child` `:last-child` `:nth-child()` `:nth-last-child()` `:not()` `:is()` `:where()` |
| 対応 | `:where()` の詳細度は 0。`:is()` と `:not()` は引数のうち最大の詳細度を使う |
| 部分対応 | `@media` は `width` `height` の `min-` `max-`、`orientation`、`prefers-color-scheme`、`prefers-reduced-motion`、`prefers-contrast`、`platform`。`(400px < width <= 600px)` のような範囲、`and` `or` `not` と括弧の入れ子も使える。読めない条件は警告を出し、成り立たないものとして残りだけで決める |
| 部分対応 | `filter` と `backdrop-filter`（`blur` `drop-shadow` と色の関数）は、CPU で描くホストでは自前で、Web ではブラウザの `ctx.filter` で描く。`drop-shadow` のぼかしは標準偏差で、向きは要素の変形に従う。縦横の倍率が違う変形の中のぼかしは、平均の倍率にする。`radial-gradient()` は大きさの数値指定が未対応。`background-image: url()` は読むだけで、まだ描かない |
| 部分対応 | `direction: rtl` は flex、grid、ブロックの子と段落を左右反対に置き、`margin-inline-*` などの始まりと終わりを入れ替える。絶対配置の位置は未対応 |
| 対応 | `position: sticky`（`top` `right` `bottom` `left`）。最も近いスクロールする祖先の余白の内側を基準にし、親の中身の範囲で動く |
| 部分対応 | `display: inline` は文章の一部になる（箱の背景と余白は描かない）。`inline-block` `inline-flex` `inline-grid` はブロックの中で行に並び、基線でそろい、`text-align` で寄せる。`vertical-align` は未対応 |
| 対応 | `@supports` の `(プロパティ: 値)`、`selector()`、`not` `and` `or` |
| 部分対応 | `@container` は `width` `height` の条件と `orientation`。`container-type` `container-name` `container`。`cqw` などの単位は未対応 |
| 対応 | `@keyframes`、`!important`、詳細度、継承、`var()` と独自プロパティ |
| 部分対応 | ファイル冒頭の条件を付けないローカル CSS の `@import` をコンパイラが展開する。外部 URL や CSS Modules の読み込みには使えない |
| 未対応 | 擬似要素、`[name^=]` などの部分一致、`@font-face` `@layer` |
| 未対応 | `accent-color`。部品の色は `.ruvo-checked > .ruvo-switch-mark` などの CSS で変える |

## 値

| 状態 | 内容 |
|---|---|
| 対応 | `px` `em` `rem` `%` `pt` `vw` `vh` `vmin` `vmax` と `dv*` `sv*` `lv*`(どれも現在の画面の大きさ) |
| 対応 | Grid の列と行の `fr` `minmax()` `repeat()` `auto-fill` `auto-fit` `fit-content()` `min-content` `max-content` |
| 対応 | `calc()` `min()` `max()` `clamp()`。割合と長さを混ぜられる。割合の基準によって結果の式が4通り以上に分かれる複雑な組み合わせだけは、未対応の値として警告を出す |
| 対応 | 展開できない `var()` と、展開した値が読めない宣言は、`unset` と同じになる（前の宣言には戻らない） |
| 対応 | 長さは約3,355万 px まで。それより大きい値は、ブラウザと同じように上限に収める |
| 対応 | `env(safe-area-inset-*)`、`env(keyboard-inset-height)` |
| 対応 | 16進数、`rgb()` `hsl()` `hwb()` `lab()` `lch()` `oklab()` `oklch()`、色名、`transparent`、`currentColor` |
| 部分対応 | `lab()` `lch()` `oklab()` `oklch()` を含むグラデーションは、ブラウザと同じように Oklab で混ぜる。遷移とアニメーションの途中の色は、どの書き方でも sRGB で混ぜる（ブラウザは、これらの色を Oklab で混ぜる） |
| 部分対応 | `inherit` `initial` `unset` は、対応するすべてのプロパティで使える。`all` と `revert` は未対応 |
| 未対応 | `color-mix()` `color()` などの新しい色、`url()`、`ch` `ex` などの単位 |

## プロパティ

| 状態 | 内容 |
|---|---|
| 対応 | `width` `height` `min-*` `max-*` `aspect-ratio` `box-sizing` `margin*` `padding*` `gap` `row-gap` `column-gap` |
| 対応 | `flex` `flex-direction` `flex-wrap` `flex-flow` `flex-grow` `flex-shrink` `flex-basis` `justify-content` `align-*` `order` |
| 対応 | `justify-content` と `align-content` の `start` `end` は並びを逆にしても変わらず、`flex-start` `flex-end` は並びの向きに従う。`left` `right` は `justify-content` だけで使え、縦の並びでは `start` と同じ |
| 部分対応 | `flex-wrap: wrap-reverse` の `align-items` と `align-self` は、`start` `end` を `flex-start` `flex-end` と同じに扱う |
| 対応 | `margin: auto`。`display: block` の中では、ブロックの子の左右だけが余りを分け、上下と `inline-block` などの子では 0 になる |
| 対応 | `border*`(実線だけ。`border-style` を書かない枠線は描かない)、`outline` `outline-width` `outline-style` `outline-color` `outline-offset`(輪郭は中身の後、位置を指定した子の前に描く) `opacity` `object-fit` `box-shadow` |
| 対応 | 重なり順。`z-index` は位置を指定した要素と flex / grid の子に効く。`opacity` `transform` `filter` `backdrop-filter` `z-index` などが作る範囲の中で比べ、`order` も反映する |
| 部分対応 | `border-radius` の `%` は縦横別に決まり、正方形でない要素の `50%` はだ円になる。`40px / 10px` のように縦横を分けた書き方は未対応。ぼかした影は、最も大きい角の半径をすべての角に使う（Web を除く） |
| 対応 | `color` `font-family` `font-size` `font-weight` `font-style` `letter-spacing` `line-height` `text-align` `white-space` `text-overflow` |
| 部分対応 | `white-space: pre` と `pre-wrap` のタブは 8 文字ごとの位置へ進む(`tab-size` は未対応)。間隔は、段落の最初の文字の書式で決まる。末尾の改行は行を増やさない(`textarea` を除く)。`text-overflow: ellipsis` は行ごとに省略する |
| 対応 | `cursor` `visibility` `pointer-events` `transform-origin` |
| 部分対応 | `user-select` は `auto` `text` `none`。子に継承し、段落の途中の `none` は見た目では選べるがコピーには含めない |
| 対応 | `grid-template-columns` `grid-template-rows` `grid-auto-*` `grid-column*` `grid-row*` `justify-items` `justify-self` `place-*` |
| 対応 | Grid の `grid-template-areas`、線の名前、`grid-area` などでの名前の指定、省略形の `grid` と `grid-template` |
| 未対応 | Grid の `subgrid` |
| 部分対応 | Grid の線の番号と `span` は 1000 まで。絶対配置の子の `grid-column` と `grid-row` は無視する |
| 部分対応 | `display` は `flex` `grid` `block` `none` と `inline` `inline-block` `inline-flex` `inline-grid`（制限は上の行を参照） |
| 部分対応 | `position` は `static` `relative` `absolute` `fixed`。`sticky` は上の表を参照。`fixed` は、`transform` か `filter` のある祖先があれば、画面でなくその祖先を基準にする。`absolute` と `fixed` の要素には、基準になる祖先より内側にある `overflow` の切り抜きとスクロールは及ばない |
| 部分対応 | `overflow` は `auto` は `scroll` と同じ。`overflow-x: clip` と `overflow-y: clip` は、その軸だけを切り抜き、角を丸めない。スクロールバーは動かしている間だけ重ねて描く。`row-reverse`、`column-reverse`、`wrap-reverse`、`rtl` では、ブラウザーと同じく始まりを 0 として左と上へ負の値で動く |
| 部分対応 | `background` は 1つの色か `linear-gradient()`。位置は `%` だけで、負の値や 100% を超える値も使える。画像は未対応。枠線の内側を基準にし、枠線の下では繰り返す |
| 部分対応 | `transform` は 2 次元だけ。種類の違う変形の間のアニメーションは、行列を分けて求める |
| 部分対応 | `text-decoration` は `underline` と `line-through`。色と種類は未対応 |
| 対応 | `transition` `animation` と、個別の `transition-*` `animation-*`。`steps()` は `jump-start` `jump-end` `jump-none` `jump-both` に対応。`linear()` は未対応。`translate` `rotate` `scale` は平面の変形だけ。`!important` の宣言はアニメーションに勝ち、`@keyframes` の中の `!important` は無視する |
| 未対応 | `float` `clip-path` `mask` `text-shadow` `text-transform` `border-style` の破線 |

`fonts/` に置いた（または `import` した）`.ttf`、`.otf`、`.ttc` は、フォントの中の書体名を `font-family` に書いて使う。複数の書体をまとめた `.ttc` は、ブラウザが読めないため Web では使えない。
