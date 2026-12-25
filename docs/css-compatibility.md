# CSSの対応状況

[共通エンジン](rust-engine.md) が解釈する CSS の一覧です。構文エラーはコンパイル時に検出し、未対応の宣言、値、セレクターにはエンジンから警告を出します。`velix check`、`lint`、`build`、`dev` などの CLI も同じ判定の警告をファイル名と行番号付きで表示します（`var()` を含む値と `style` 属性は実行中の警告だけです）。
Web でも同じエンジンがスタイルを計算します。利用可能なフォント、文字の計測、解像度には環境差があります。

## セレクターとルール

| 状態 | 内容 |
|---|---|
| 対応 | 要素、`.class`、`#id`、`*`、`[name]`、`[name="value"]`、子孫、`>`、`+`、`~`、一覧、入れ子(`&`) |
| 対応 | `:hover` `:active` `:focus` `:focus-visible` `:focus-within` `:disabled` `:checked` `:root` |
| 対応 | `:first-child` `:last-child` `:nth-child()` `:nth-last-child()` `:not()` `:is()` `:where()` |
| 対応 | `:where()` の詳細度は 0。`:is()` と `:not()` は引数のうち最大の詳細度を使う |
| 部分対応 | `@media` は `width` `height` の `min-` `max-`、`orientation`、`prefers-color-scheme`、`prefers-reduced-motion`、`prefers-contrast` |
| 部分対応 | `filter` と `backdrop-filter`（`blur` `drop-shadow` と色の関数）は Web だけが描く。`blur` と `drop-shadow` はブラウザの `ctx.filter` に従う。`radial-gradient()` は大きさの数値指定が未対応。`background-image: url()` は読むだけで、まだ描かない |
| 部分対応 | `direction: rtl` は flex、grid、ブロックの子と段落を左右反対に置き、`margin-inline-*` などの始まりと終わりを入れ替える。絶対配置の位置、片側だけの `margin: auto`、左へのスクロールは未対応 |
| 対応 | `position: sticky`（`top` `right` `bottom` `left`）。最も近いスクロールする祖先を基準にし、親の枠の中で動く |
| 部分対応 | `display: inline` は文章の一部になる（箱の背景と余白は描かない）。`inline-block` `inline-flex` `inline-grid` はブロックの中で行に並び、基線でそろい、`text-align` で寄せる。`vertical-align` は未対応 |
| 対応 | `@supports` の `(プロパティ: 値)`、`selector()`、`not` `and` `or` |
| 部分対応 | `@container` は `width` `height` の条件と `orientation`。`container-type` `container-name` `container`。`or` と `cqw` などの単位は未対応 |
| 対応 | `@keyframes`、`!important`、詳細度、継承、`var()` と独自プロパティ |
| 部分対応 | ファイル冒頭の条件を付けないローカル CSS の `@import` をコンパイラが展開する。外部 URL や CSS Modules の読み込みには使えない |
| 未対応 | 擬似要素、`[name^=]` などの部分一致、`@font-face` `@layer` |

## 値

| 状態 | 内容 |
|---|---|
| 対応 | `px` `em` `rem` `%` `pt` `vw` `vh` `vmin` `vmax` と `dv*` `sv*` `lv*`(どれも現在の画面の大きさ) |
| 対応 | Grid の列と行の `fr` `minmax()` `repeat()` `auto-fill` `auto-fit` `fit-content()` `min-content` `max-content` |
| 対応 | `calc()` `min()` `max()` `clamp()` |
| 対応 | `env(safe-area-inset-*)`、`env(keyboard-inset-height)` |
| 対応 | 16進数、`rgb()` `hsl()`、色名、`transparent`、`currentColor` |
| 部分対応 | `inherit` `initial` `unset` は よく使うプロパティだけ |
| 未対応 | `oklch()` `color-mix()` などの新しい色、`url()`、`ch` `ex` などの単位 |

## プロパティ

| 状態 | 内容 |
|---|---|
| 対応 | `width` `height` `min-*` `max-*` `aspect-ratio` `box-sizing` `margin*` `padding*` `gap` `row-gap` `column-gap` |
| 対応 | `flex` `flex-direction` `flex-wrap` `flex-flow` `flex-grow` `flex-shrink` `flex-basis` `justify-content` `align-*` `order` |
| 対応 | `border*`(実線だけ)、`outline` `outline-offset` `opacity` `object-fit` `box-shadow` |
| 対応 | 重なり順。`z-index` は位置を指定した要素と flex / grid の子に効く。`opacity` `transform` `filter` `backdrop-filter` `z-index` などが作る範囲の中で比べ、`order` も反映する |
| 部分対応 | `border-radius` の `%` は縦横別に決まり、正方形でない要素の `50%` はだ円になる。`40px / 10px` のように縦横を分けた書き方は未対応。ぼかした影は、最も大きい角の半径をすべての角に使う（Web を除く） |
| 対応 | `color` `font-family` `font-size` `font-weight` `font-style` `letter-spacing` `line-height` `text-align` `white-space` `text-overflow` |
| 対応 | `cursor` `visibility` `pointer-events` `transform-origin` |
| 部分対応 | `user-select` は `auto` `text` `none`。子に継承し、段落の途中の `none` は見た目では選べるがコピーには含めない |
| 対応 | `grid-template-columns` `grid-template-rows` `grid-auto-*` `grid-column*` `grid-row*` `justify-items` `justify-self` `place-*` |
| 対応 | Grid の `grid-template-areas`、線の名前、`grid-area` などでの名前の指定、省略形の `grid` と `grid-template` |
| 未対応 | Grid の `subgrid` |
| 部分対応 | Grid の線の番号と `span` は 1000 まで。絶対配置の子の `grid-column` と `grid-row` は無視する |
| 部分対応 | `display` は `flex` `grid` `block` `none` と `inline` `inline-block` `inline-flex` `inline-grid`（制限は上の行を参照） |
| 部分対応 | `position` は `static` `relative` `absolute` `fixed`。`sticky` は上の表を参照。`fixed` は、`transform` か `filter` のある祖先があれば、画面でなくその祖先を基準にする。`position` のない親の `overflow: hidden` は、CSS と違い、中の `absolute` も切り抜く |
| 部分対応 | `overflow` は `auto` は `scroll` と同じ。スクロールバーは描かない |
| 部分対応 | `background` は 1つの色か `linear-gradient()`。位置は `%` だけ。画像は未対応。枠線の内側を基準にし、枠線の下では繰り返す |
| 部分対応 | `transform` は 2 次元だけ。種類の違う変形の間のアニメーションは、行列を分けて求める |
| 部分対応 | `text-decoration` は `underline` と `line-through`。色と種類は未対応 |
| 対応 | `transition` `animation` と、個別の `transition-*` `animation-*`。`translate` `rotate` `scale` は平面の変形だけ。`!important` の宣言はアニメーションに勝ち、`@keyframes` の中の `!important` は無視する |
| 未対応 | `float` `clip-path` `mask` `text-shadow` `text-transform` `border-style` の破線 |

`import` した `.ttf`、`.otf`、`.ttc` は、フォントの中の書体名を `font-family` に書いて使う。複数の書体をまとめた `.ttc` は、ブラウザが読めないため Web では使えない。
