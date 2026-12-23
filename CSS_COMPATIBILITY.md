# CSSの対応状況

Engineが解釈するCSSの一覧。対応していない宣言、値、セレクターは、ファイル名と行番号を付けて警告する。
ブラウザで開くWebホストも同じEngineを使うので、結果はOSによって変わらない。

## セレクターとルール

| 状態 | 内容 |
|---|---|
| 対応 | 要素、`.class`、`#id`、`*`、`[name]`、`[name="value"]`、子孫、`>`、`+`、`~`、一覧、入れ子(`&`) |
| 対応 | `:hover` `:active` `:focus` `:focus-visible` `:focus-within` `:disabled` `:checked` `:root` |
| 対応 | `:first-child` `:last-child` `:nth-child()` `:nth-last-child()` `:not()` `:is()` |
| 部分対応 | `:where()`: `:is()` と同じ詳細度になる(標準では0) |
| 部分対応 | `@media`: `width` `height` の `min-` `max-`、`orientation`、`prefers-color-scheme`、`prefers-reduced-motion` |
| 対応 | `@keyframes`、`!important`、詳細度、継承、`var()` と独自プロパティ |
| 未対応 | 擬似要素、`[name^=]` などの部分一致、`@import` `@font-face` `@supports` `@layer` `@container` |

## 値

| 状態 | 内容 |
|---|---|
| 対応 | `px` `em` `rem` `%` `pt` `vw` `vh` `vmin` `vmax` と `dv*` `sv*` `lv*`(どれも現在の画面の大きさ) |
| 対応 | `calc()` `min()` `max()` `clamp()` |
| 対応 | `env(safe-area-inset-*)`、`env(keyboard-inset-height)` |
| 対応 | 16進数、`rgb()` `hsl()`、色名、`transparent`、`currentColor` |
| 部分対応 | `inherit` `initial` `unset`: よく使うプロパティだけ |
| 未対応 | `oklch()` `color-mix()` などの新しい色、`url()`、`ch` `ex` などの単位 |

## プロパティ

| 状態 | 内容 |
|---|---|
| 対応 | `width` `height` `min-*` `max-*` `aspect-ratio` `box-sizing` `margin*` `padding*` `gap` `row-gap` `column-gap` |
| 対応 | `flex` `flex-direction` `flex-wrap` `flex-flow` `flex-grow` `flex-shrink` `flex-basis` `justify-content` `align-*` `order` |
| 対応 | `border*`(実線だけ)、`border-radius` `outline` `outline-offset` `opacity` `z-index` `object-fit` `box-shadow` |
| 対応 | `color` `font-family` `font-size` `font-weight` `font-style` `letter-spacing` `line-height` `text-align` `white-space` `text-overflow` |
| 対応 | `cursor` `visibility` `pointer-events` `transform-origin` |
| 部分対応 | `display`: `flex` `block` `none`。`grid` と `inline*` は未対応 |
| 部分対応 | `position`: `static` `relative` `absolute` `fixed`。`sticky` は未対応 |
| 部分対応 | `overflow`: `auto` は `scroll` と同じ。スクロールバーは描かない |
| 部分対応 | `background`: 1つの色か `linear-gradient()`。位置は `%` だけ。画像は未対応 |
| 部分対応 | `transform`: 2次元だけ |
| 部分対応 | `text-decoration`: `underline` と `line-through`。色と種類は未対応 |
| 部分対応 | `transition` `animation`: 一括指定だけ。個別の `transition-*` `animation-*` は未対応 |
| 未対応 | `grid*` `float` `filter` `backdrop-filter` `clip-path` `mask` `text-shadow` `text-transform` `border-style` の破線 |

`import` した `.ttf` と `.otf` は、フォントの中の書体名を `font-family` に書いて使う。
