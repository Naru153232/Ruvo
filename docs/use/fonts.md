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
