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
| 対応 | `@media` の `width` `height` `aspect-ratio` `orientation` `resolution` `prefers-color-scheme` `prefers-reduced-motion` `prefers-contrast` などと、Ruvo だけの `platform`。`min-` `max-`、`(400px < width <= 600px)` のような範囲、`and` `or` `not`、括弧の入れ子、`,` の一覧も使える |
| 対応 | `filter` と `backdrop-filter`（`blur` `drop-shadow` と色の関数）。ぼかしと影の向きは要素の変形に従い、縦横の倍率が違えばだ円に広がる |
| 対応 | `direction: rtl` は flex、grid、ブロックの子、絶対配置の位置、段落を左右反対に置き、`margin-inline-*` などの始まりと終わりを入れ替える |
| 対応 | `position: sticky`（`top` `right` `bottom` `left`）。最も近いスクロールする祖先の余白の内側を基準にし、親の中身の範囲で動く |
| 対応 | `display: inline` は文章の一部になり、背景、枠線、左右の余白も行の断片ごとに付く。`inline-block` `inline-flex` `inline-grid` はブロックの中で行に並ぶ。`vertical-align` は `baseline` `top` `middle` `bottom` `text-top` `text-bottom` `sub` `super` と長さ、割合。文字のない `inline` の要素は描かず、`inline` の要素の `opacity` と `transform` は効かない |
| 対応 | `@supports` の `(プロパティ: 値)`、`selector()`、`not` `and` `or` |
| 対応 | `@container` の `width` `height` `aspect-ratio` `orientation` の条件。`container-type` `container-name` `container` と、`cqw` `cqh` `cqi` `cqb` `cqmin` `cqmax` |
| 対応 | `@keyframes`、`!important`、詳細度、継承、`var()` と独自プロパティ |
| 対応 | ファイル冒頭のローカル CSS の `@import`。`layer`、`layer(名前)`、`supports()`、`@media` の条件も付けられる。外部 URL は、アプリの中身を配布後に変えないために読まない |
| 対応 | `@layer`。入れ子、名前の一覧、名前のない層、`revert-layer`。`!important` では層の順番が逆になる |
| 対応 | 擬似要素 `::placeholder` (`color` だけ) と `::selection` (`background-color` だけ)。ほかの宣言は警告になる |
| 対応 | `scrollbar-color`。1つ目の色がスクロールバーのつまみの色で、溝は描かない |
| 対応 | Ruvo だけの変数 `--ruvo-scrollbar-fade-delay` `--ruvo-scrollbar-fade-duration` `--ruvo-caret-blink-duration`。スクロールバーが消えるまでの時間と、キャレットの点滅の時間 |
| 対応 | `[name^=]` `[name$=]` `[name*=]` `[name~=]` `[name\|=]` と、大文字小文字の指定 `i` `s` |
| 対応 | `::before` `::after`（`:before` `:after` も）。`content` は文字列、`attr()`（代わりの値も）、連結、`none` `normal`。`input`、画像、動画、`canvas`、`svg`、OS の部品には箱を作らない |
| 対応 | `@font-face`。ローカルの `url()` と `local()`、`font-weight` の範囲、`font-style`（`oblique` は斜体と同じ）、`unicode-range`。`url()` を `local()` より先に試す。外部 URL、`data:`、WOFF は使えない |
| 未対応 | `::first-line` `::first-letter` などのほかの擬似要素、`content` の `counter()` `url()` と引用符の値 |
| 対応 | `accent-color`（継承する）。チェックボックス、スイッチ、ラジオ、スライダー、進み具合などの色を変え、`color` などの props の指定が勝つ。色を変えられない OS の部品（macOS のスイッチやチェックボックスなど）は Ruvo が描く。終わりの分からない進み具合と Spinner は OS の色のまま。`.ruvo-checked > .ruvo-switch-mark` などの CSS は、Ruvo が描くとき (`native={false}` など) だけ効く |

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
| 対応 | `lab()` `lch()` `oklab()` `oklch()` を含むグラデーション、遷移、アニメーションの途中の色は、ブラウザと同じように Oklab で混ぜる |
| 対応 | `inherit` `initial` `unset` `revert` `revert-layer` は、`all` を含むすべてのプロパティで使える |
| 対応 | `color-mix()`（色の空間と色相の混ぜ方も）、`color()`（`srgb` `srgb-linear` `display-p3` `a98-rgb` `prophoto-rgb` `rec2020` `xyz`）、`light-dark()`（OS の明暗に従う）、相対色の書き方。混ぜるときの `none` は 0 |
| 対応 | `ch` `ex` `cap` `ic` `lh` `rlh`。フォントの実測値は使わず、`ch` `ex` は 0.5em、`cap` は 0.7em、`ic` は 1em、`line-height: normal` は 1.2 として計算する |

## プロパティ

| 状態 | 内容 |
|---|---|
| 対応 | `width` `height` `min-*` `max-*` `aspect-ratio` `box-sizing` `margin*` `padding*` `gap` `row-gap` `column-gap` |
| 対応 | `flex` `flex-direction` `flex-wrap` `flex-flow` `flex-grow` `flex-shrink` `flex-basis` `justify-content` `align-*` `order` |
| 対応 | `justify-content` と `align-content` の `start` `end` は並びを逆にしても変わらず、`flex-start` `flex-end` は並びの向きに従う。`left` `right` は `justify-content` だけで使え、縦の並びでは `start` と同じ |
| 対応 | `flex-wrap: wrap-reverse`。`align-items` と `align-self` の `start` `end` は変わらず、`flex-start` `flex-end` は並びの向きに従う |
| 対応 | `margin: auto`。`display: block` の中では、ブロックの子の左右だけが余りを分け、上下と `inline-block` などの子では 0 になる |
| 対応 | `border*`(`border-style` は `solid` `dashed` `dotted` `double` `groove` `ridge` `inset` `outset`。`outline-style` も同じで、角の丸みに従う。`border-style` を書かない枠線は描かない)、`outline` `outline-width` `outline-style` `outline-color` `outline-offset`(輪郭は中身の後、位置を指定した子の前に描く) `opacity` `object-fit` `box-shadow` |
| 対応 | 重なり順。`z-index` は位置を指定した要素と flex / grid の子に効く。`opacity` `transform` `filter` `backdrop-filter` `z-index` などが作る範囲の中で比べ、`order` も反映する |
| 対応 | `border-radius`。`%` は縦横別に決まり、`40px / 10px` のように縦横を分けて書ける。影も角ごとの丸みに従う |
| 一部 | `font-variant-numeric` は `normal` と `tabular-nums`。Parley で配置する文字で、書体の `tnum` を使う。[数字の幅を揃える](use/fonts.md#数字の幅を揃える) |
| 対応 | `color` `font-family` `font-size` `font-weight` `font-style` `letter-spacing` `line-height` `text-align` `white-space` `text-overflow` |
| 対応 | `white-space: pre` と `pre-wrap` のタブと、`tab-size`（空白の数か長さ）。間隔は、段落の最初の文字の書式で決まる。末尾の改行は行を増やさない(`textarea` を除く)。`text-overflow: ellipsis` は行ごとに省略する |
| 対応 | `cursor` `visibility` `pointer-events` `transform-origin` |
| 対応 | `user-select` の `auto` `text` `none` `all` `contain`。`none` の文字は選んだ色を付けず、コピーにも含めない |
| 対応 | `grid-template-columns` `grid-template-rows` `grid-auto-*` `grid-column*` `grid-row*` `justify-items` `justify-self` `place-*` |
| 対応 | Grid の `grid-template-areas`、線の名前、`grid-area` などでの名前の指定、省略形の `grid` と `grid-template` |
| 対応 | Grid の `subgrid`（行と列、入れ子、線の名前、`repeat(auto-fill)`、`gap` の引き継ぎ）。`gap: normal` は警告になり、`subgrid` の子は親の Grid とベースラインを共有しない |
| 対応 | `float` と `clear`（`left` `right` `inline-start` `inline-end`、`clear` は `both` も）。文字、`inline-block`、後ろのブロックが回り込む。`display: flow-root`、`overflow` が `visible` でない要素、flex、grid は float を中に収める。float の横のタブは段落の全幅で計算する |
| 対応 | 絶対配置の子の `grid-column` と `grid-row`。Grid の線の番号と `span` は、ブラウザと同じように上限（10,000）に収める |
| 対応 | `display` の `flex` `grid` `block` `none` `contents` `inline` `inline-block` `inline-flex` `inline-grid` |
| 対応 | `position` の `static` `relative` `absolute` `fixed` `sticky`。`fixed` は、`transform` `perspective` `filter` などのある祖先があれば、画面でなくその祖先を基準にする。`absolute` と `fixed` の要素には、基準になる祖先より内側にある `overflow` の切り抜きとスクロールは及ばない |
| 対応 | `overflow` の `visible` `hidden` `clip` `scroll` `auto` と、軸ごとの指定。`clip` は、指定した軸だけを切り抜ける。スクロールバーは場所を取らず、動かしている間だけ重ねて描く。`row-reverse`、`column-reverse`、`wrap-reverse`、`rtl` では、ブラウザーと同じく始まりを 0 として左と上へ負の値で動く |
| 対応 | `overscroll-behavior` と軸ごとの指定 (`auto` `contain` `none`)。`contain` と `none` は余りを外側に渡さない。`none` は端より先へ引かない |
| 対応 | `background` と `background-*`。複数の画像の重ね合わせ、`url()`、`linear-gradient()` `radial-gradient()` と `repeating-*`、位置、大きさ（`cover` `contain` も）、繰り返し（`space` `round` も）、`background-origin` `background-clip` `background-attachment`。位置と大きさはアニメーションできる |
| 対応 | `conic-gradient()` `repeating-conic-gradient()`。Web は `createConicGradient` の無いブラウザでは最初の色で塗る |
| 対応 | `background-clip: text`（`-webkit-` も）。`input` と `textarea` では背景が出ない。3D 変形した子の文字は切り抜かない |
| 対応 | `text-shadow`（複数、ぼかし、アニメーション） |
| 対応 | `text-transform`。コピーと読み上げは元の文字を使う。言語ごとの大文字小文字の違い（tr、el、nl など）は扱わない |
| 対応 | `clip-path` の `inset()` `circle()` `ellipse()` `polygon()` `path()` と基準の箱の指定。当たり判定も切り抜く。`rect()` `xywh()` `shape()` `url(#id)` とアニメーションは使えない |
| 対応 | `mask` と `mask-*`。グラデーション、`url()` の画像、輝度、`mask-composite` の `add` `intersect`。画像を読み込むまで（失敗した場合も）中身は見えない。`subtract` `exclude`、`no-clip`、`mask-border`、アニメーションは使えない |
| 対応 | `transform` と `translate` `rotate` `scale`。`rotateX()` `rotate3d()` `translateZ()` `matrix3d()` `perspective()` など、奥行きのある変形も使える。種類の違う変形の間のアニメーションは、行列を分けて求める |
| 対応 | `perspective` `perspective-origin` `transform-style` `backface-visibility`。`preserve-3d` の中は奥から順に描く。交差する面は切り分けず、面ごとの前後で決める |
| 対応 | `text-decoration` と `text-decoration-line`（`underline` `overline` `line-through`）、`-style`（`solid` `double` `dotted` `dashed` `wavy`）、`-color`、`-thickness`、`text-underline-offset`。線は文字の下の部分を避けない |
| 対応 | `transition` `animation` と、個別の `transition-*` `animation-*`。`steps()` は `jump-start` `jump-end` `jump-none` `jump-both` に対応。`linear()` も使える。`!important` の宣言はアニメーションに勝ち、`@keyframes` の中の `!important` は無視する |

`fonts/` に置いた（または `import` した）`.ttf`、`.otf`、`.ttc` は、フォントの中の書体名を `font-family` に書いて使う。複数の書体をまとめた `.ttc` は、ブラウザが読めないため Web では使えない。
