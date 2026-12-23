# 開発中の更新の流れ

> 状態: 設計段階（未実装）。メッセージの形は設計文書 v1 に基づく予定の内容です。

## 通常の開発の流れ

```text
TypeScript / TSX / CSS
    ↓
変更ファイルだけを変換
    ↓
実行中の Rust Engine へ送信
    ↓
画面更新
```

Rust は再コンパイルしません。変換と送信だけで画面が変わります。

## 接続

1. Engine（クライアント）が CLI（サーバー）に接続します。
2. Engine が `hello` を送ります。`protocol` が一致しない場合、CLI は接続を切ります。
3. CLI が、すべてのモジュールとスタイルを `update` で送ります。
4. Engine が `applied` を返します。

## メッセージ

すべて JSON で、`type` で区別します。

### Engine → CLI

- `hello {protocol: 1, token, platform}`
  - トークンが合わない場合、CLI は接続を切ります。

- `applied {rev, ms}`
  - 更新が適用されたことを知らせます。

- `error {rev?, message, module?, line?, column?}`
  - エラーを知らせます。

### CLI → Engine

- `update {rev, entry, modules: [{id, code, map?}], styles: [{id, css}], removed: [id]}`
  - 接続直後は、すべてのモジュールとスタイルを送ります。
  - それ以降は、変更された分だけを送ります。
  - 再接続したときも、すべてを送り直します。

## エラーのとき

エラーが起きても、Engine は直前の画面を保ち、終了しません。エラーの内容は CLI に返し、CLI はファイル、行、列を表示します。

## 複数の Engine

1 つの CLI に、複数の Engine が同時に接続できます。たとえば macOS と iOS シミュレーターに、同じ変更を同時に送れます。

## 関連ページ

- [Compiler](compiler.md)
- [Runtime と SDK](runtime-sdk.md)
- [Platform Abstraction](platform-abstraction.md)
