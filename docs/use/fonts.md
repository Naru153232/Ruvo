# フォント

プロジェクトの直下の `fonts/` に `.ttf`、`.otf`、`.ttc` を置くと使える。`import` も設定も要らない。
開発中（`ruvo dev`）もビルド（`ruvo build`）も、置いたフォントが自動で入る。サブフォルダーも対象。

```
my-app/
  fonts/
    NotoSansJP-Regular.ttf
    NotoSansJP-Bold.ttf
  src/App.tsx
```

```css
.title {
    font-family: "Noto Sans JP";
    font-weight: 700;
}
```

- `font-family` には、ファイル名ではなくフォントの中の書体名を書く。名前は `ruvo dev` の
  `Loaded the font: ...` の行で分かる。
- 太さや斜体は、そのファイルを置けば `font-weight` と `font-style` で選ばれる。
- OS のフォントにない文字の表示にも使われる。
- 1 ファイルは 32 MiB まで。アプリの容量は置いたファイルの分だけ増える。
- `.woff` と `.woff2` は使えない。複数の書体をまとめた `.ttc` は Web では使えない。
- 開発中にファイルを消しても、アプリを起動し直すまでは使えるままになる。

## iOS の既定の書体

iOS では `system-ui, sans-serif` を既定にする。`system-ui` を先頭にした場合は、文字サイズに応じて可変フォントの `opsz` 軸も指定する。アプリで `font-family` を指定すればそちらが優先される。以前の既定の書体に戻すには `font-family: sans-serif` を指定する。

## 数字の幅を揃える

時刻や金額の桁を揃えるときは `font-variant-numeric: tabular-nums` を使う。子にも継承される。`normal` で書体の標準に戻る。

```css
.time { font-variant-numeric: tabular-nums; }
.time .label { font-variant-numeric: normal; }
```

Ruvo が Parley で配置する文字に、選択中の書体の OpenType 機能 `tnum` を使う。日本語の書体や太さは変えない。機能を持たない書体、Web の Canvas、OS が独自に描く部品には適用されない。

## `@font-face`

CSS で書体に別名や太さを指定するときは `@font-face` を使う。`url()` は CSS ファイルからの相対パスで、
指したファイルは `fonts/` の外にあっても開発中とビルドに自動で入る。

```css
@font-face {
    font-family: "Brand";
    src: local("Brand Sans"), url("./assets/Brand-Bold.ttf");
    font-weight: 700;
}
```

- 使える記述子は `font-family`、`src`、`font-weight`（範囲も可）、`font-style`、`unicode-range`。
  `font-display` は書いても何もしない。ほかは警告する。
- `src` は同梱した `.ttf`、`.otf`、`.ttc` の `url()` と `local()`。`url()` を先に使い、使えるものが
  ないときに `local()` を使う。
- `local()` の名前は、ネイティブでは書体名、Web ではブラウザの規則（正式名か PostScript 名）で探す。
- `https:` などの外部 URL と `data:` は読まず、警告する。`.woff` と `.woff2` の指定は飛ばす。
- `font-weight` の範囲は、可変フォントの軸に任せる。`oblique` は `italic` と同じに扱う。
- `.ttc` は、ネイティブでは `font-family` だけを置き換える。
