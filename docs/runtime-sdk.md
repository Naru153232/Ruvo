# Runtime と SDK

> 状態: 設計段階（未実装）。メッセージの形は設計文書 v1 に基づく予定の内容です。

## 役割

Velix Runtime は、変換済みの JavaScript を実行し、その結果を Engine に伝えます。TypeScript SDK（`packages/velix`）は、アプリが使う API を提供します。

- SDK は特定の JavaScript エンジンや Node.js の API に依存しません。
- JavaScript の実行環境は、Platform Abstraction の trait の裏に置きます。iOS では JIT が使えないため、インタープリターか JavaScriptCore を使う予定です。Web ではブラウザ自身の JS を使います。

## タグ（v1）

v1 で使うタグは次のとおりです。

- `view`
- `text`
- `button`
- `input`
- `image`

スタイルは、`class` と `style` 属性で指定します。

## JS と Engine の境界

呼び出し回数を抑えるため、変更は 1 フレーム分まとめて渡します。要素の id は JS 側で採番します。

### `__velix.commit(ops)`

`ops` は配列の配列です。次の操作を使います。

| 操作 | 形式 | 意味 |
|---|---|---|
| 作成 | `["create", id, tag]` | 要素を作る |
| 文字列 | `["text", id, text]` | テキストノードを作る |
| 文字列の変更 | `["setText", id, text]` | テキストを変える |
| 属性 | `["prop", id, name, value]` | 属性を設定する |
| 挿入 | `["insert", parent, child, beforeOrNull]` | 子要素を挿入する |
| 削除 | `["remove", id]` | 要素を削除する |
| ルート | `["root", id]` | ルート要素を指定する |

### `__velix.onEvent((id, type, payload) => void)`

Engine から JS へのイベントです。画面の要素に紐づくものは、その要素の id を使います。画面に紐づかないもの（一時停止、再開、画面情報の変化など）は、id に `0` を使います。

## 更新の方法

変更されたモジュールと、その依存元を再評価して再マウントします。

状態の保持（ホットリロード時に状態を残すこと）は、後の段階で扱う予定です。v1 では対象外です。

## 関連ページ

- [Compiler](compiler.md)
- [開発中の更新の流れ](dev-update-flow.md)
