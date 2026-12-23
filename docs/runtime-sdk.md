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

## SDK の書き方

次の形のアプリが動くことを、最初の目標にします。

```tsx
import { View, Text, Button, state } from "velix";

const count = state(0);

export default function App() {
    return (
        <View className="app">
            <Text>{count.value}</Text>
            <Button onPress={() => count.value++}>+</Button>
        </View>
    );
}
```

- `View`、`Text`、`Button` は、境界のタグ `view`、`text`、`button` に対応します。
- `className` は、境界の `class` に対応します。
- `onPress` は、ボタンが押されたときのイベントです。
- `state(初期値)` は、モジュールの直下でもコンポーネントの中でも使えます。値は `.value` で読み書きします。
- 開始処理は、entry（既定は `src/App.tsx`）の default export を SDK が表示します。

## 状態の保持

ホットリロードのとき、画面の状態を残します。

- **CSS だけの変更**: JS を再評価しません。スタイルだけを差し替えます。
- **TSX の変更**: 変更されたモジュールと、その依存元を再評価します。ただし、JS の実行環境と SDK のモジュールは作り直しません。
  - SDK は、`state` の値を「モジュールの id と宣言の位置」などの安定したキーで引き継ぎます。
  - キーを取れない `state` と、対応が取れない `state` だけを初期値に戻します。
  - キーに必要な情報は Compiler が付けます。形は Compiler・SDK 担当が決め、Engine 担当に伝えます。

## エラーからの復旧

- 変換エラーや実行エラーが起きても、直前の画面と状態を保ちます。
- エラーを直して保存すると、そのまま復旧します。アプリを再起動する必要はありません。

## 更新の方法

変更されたモジュールと、その依存元を再評価して再マウントします。上の「状態の保持」の規則に従い、対応する `state` の値を引き継ぎます。

## 関連ページ

- [Compiler](compiler.md)
- [開発中の更新の流れ](dev-update-flow.md)
