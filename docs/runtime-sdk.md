# Runtime と SDK

> 状態: 実装あり（PR #3、#4、main には未統合）。`View`、`Text`、`Button`、`state`、`className`、`onPress`、フックと、pause、resume、viewport を実装しています。`computed`、`effect`、`batch` は Codex が手元で実装済みで、main には未統合です。モックホストでのテストまで。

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

## JS と Rust の接続

仕様書 10 章の方針は次のとおりです。

- JSON 変換、文字列変換、メモリコピーを減らします。
- 大量の呼び出しをまとめます。
- JS から Rust のポインタを直接触れないようにします。必要に応じて、世代番号付きのハンドルを使います。
- 解放済みのメモリへのアクセス、二重解放、循環参照、無効なハンドル、スレッド間の不正アクセスを防ぎます。
- UI スレッドで重い処理を行いません。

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

## 実行方式

仕様書 9 章では、初期段階は「方式A: JavaScript ランタイム」を採用します（TypeScript を JavaScript にし、JavaScript Engine で実行する）。その後、方式B（独自中間表現）を組み合わせ、静的な UI とスタイルを事前に最適化します。方式C（AOT）は将来の研究対象です。

JavaScript Engine の候補は、JavaScriptCore、QuickJS、Hermes、V8 です。iOS では JIT が使えないため、インタープリターか JavaScriptCore を使います。

## SDK の書き方

最初の目標は、仕様書 42 章のカウンターアプリが動くことです。`App.tsx` の例を要約します。

```tsx
import { View, Text, Button, state } from "velix";

import "./App.css";

export default function App() {
    const count = state(0);

    function increment() {
        count.value++;
    }

    function reset() {
        count.value = 0;
    }

    return (
        <View className="container">
            <Text className="counter">{count.value}</Text>
            <Button className="button" onPress={increment}>＋</Button>
            <Button className="reset-button" onPress={reset}>リセット</Button>
        </View>
    );
}
```

全文と `App.css` は仕様書 42 章にあります。`examples/counter` は、その全文に従って作る予定です。

SDK の方針は次のとおりです。

- 実行時の npm 依存を持ちません。
- 既存の UI フレームワークや WebView に画面を任せません。
- 初期は Phase 2 までなので、CSS エンジンがまだ無いときは、型付きのスタイル props を一時的に使います（仕様書 42 章）。
- `className` は、CSS エンジンの `class` に対応させます。
- `computed`、`effect`、`batch` は Codex が手元で実装済みです（main には未統合）。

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
