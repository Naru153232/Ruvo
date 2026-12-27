# TypeScript SDK の仕組み

利用者向けの関数と例は [API 一覧](api/README.md) にあります。SDK には実行時の外部 npm 依存がありません。

## JSX から UI ツリーへ

[JSX ランタイム](../packages/ruvo/src/jsx-runtime.ts) は、型、プロパティと key を持つ要素を作ります。`View` などのホスト要素は文字列の種類を持ちます。関数コンポーネントは描画中に呼び出し、返された要素をたどります。

[描画処理](../packages/ruvo/src/core/render.ts) は前回のインスタンスと今回の要素を比較します。`key` がある子はキーを使い、指定がない場合は位置で対応付けます。型とキーが一致する部分はノード ID と状態を再利用します。変更は操作の配列にまとめ、Engine に一度に渡します。

## 状態と依存

[状態管理](../packages/ruvo/src/core/state.ts) はコンポーネントごとのセルと、モジュール直下のセルを分けます。コンポーネント内のフック呼び出しはコンポーネントの寿命に対応します。モジュール直下のセルの識別には、コンパイラが追加したモジュール ID と変数名を使います。

[依存の追跡](../packages/ruvo/src/core/reactive.ts) は値を読むときに依存と版を記録します。依存はコンポーネントごとに分けて持ち、状態が変わると、それを読んだコンポーネントだけを[評価し直します](decisions/partial-update.md)。`computed` は依存をたどって計算結果を再利用します。`batch` は入れ子の更新をまとめ、処理の外側で描画と effect を進めます。描画のたびに値を書き換える処理は再描画が止まらなくなるため、上限に達すると例外を報告します。

## 簡略化した指定

`View` などの要素には `center`、`gap`、`padding`、`size`、`weight` を直接指定できます。`size` は文字の大きさ、`center` は中央寄せで、数値の長さは px です。[属性の差分](../packages/ruvo/src/core/props.ts) は、これらを `style` と同じ宣言に変えて Engine へ送ります。

同じプロパティが競合した場合は、CSS ファイル < 簡略化した指定 < `style` の順に後のものが勝ちます。CSS ファイルの `!important` はどちらよりも優先します。見た目の指定は CSS を基本にし、簡略化した指定は小さな画面向けに使います。

```tsx
<View center gap={16} padding={24}>
	<Text size={32} weight="bold">
		Hello Ruvo
	</Text>
</View>
```

## イベントと復旧

[アプリとの接続](../packages/ruvo/src/core/app.ts) はノード ID から要素を探し、対象から親へハンドラーを呼び出します。Input はユーザーが入力した値とアプリから渡された値を比較して、必要な変更だけを送り返します。これにより同一の値を返すだけの入力では日本語の変換を維持できます。

開発中は SDK のルート、viewport、採番、状態を JS 実行環境内で維持します。例外時は描画を確定できたかどうかに応じて以前の要素を使います。失敗した処理が読んだ状態は購読に残し、値が直ったときに再開します。後始末と副作用は一つが失敗しても残りを実行し、複数の例外は `AggregateError` にまとめて伝えます。開発時のモジュール単位でタイマーと購読を解放します。アプリ自身が行った外部への書き込みには別途対処が必要です。

## 数値のアニメーション

[アニメーション](../packages/ruvo/src/components/animation.ts) は進行中の動作を一つのフレーム予約で駆動し、値を `batch` でまとめて反映します。ばねは初速を 0 として、減衰の強さに応じた運動方程式の解を経過時間から評価します。CSS のアニメーションとトランジションの処理は Rust にあります。

[開発時の更新](dev-update-flow.md) ・ [SDK のテスト](../packages/ruvo/test)

## SDK のフォルダー構成

`packages/ruvo/src` は用途ごとに分けます。アプリが読み込む名前 (`ruvo/camera` など) は、置き場所によらず `package.json` の `exports` で決まります。

| フォルダー | 中身 |
|---|---|
| `core/` | 描画、状態管理、実行時の土台 |
| `components/` | 画面の部品 |
| `navigation/` | 画面の移動、履歴、リンク |
| `markdown/` | Markdown |
| `i18n/` | 言語と書式 |
| `data/` | 保存、ファイル、通信、共有 |
| `device/` | カメラ、位置情報などの端末と OS の機能 |

`index.ts`、`react.ts`、`solid.ts`、`jsx-runtime.ts`、`config.ts`、`testing.ts`、型定義は直下に置きます。作成済みアプリの `tsconfig.json` が場所を指しているためです。

ファイルを足すときは `exports` と `crates/ruvo-compiler/src/sdk.rs` の両方を直します。フォルダーを足すときは、`examples/*/tsconfig.json` と `scripts/tsconfig.json` の `ruvo/*` にも足します。

## 公開名の区分

- テスト用の代役は `ruvo/testing` からまとめて読み込みます。個別の `ruvo/camera-mock` などの名前も使えます。
- `ruvo/window` はデスクトップのウィンドウ、`ruvo/windows-os` は Windows 専用、`ruvo/mac-os` は macOS 専用の機能です。`ruvo/windows` は `ruvo/windows-os` の古い名前です。
- 次の名前は SDK の内部用です。`exports` にありますが、アプリからは読み込みません。予告なく変わることがあります。
  - `-data` と `-web` で終わる名前 (`ruvo/network-data`、`ruvo/camera-web` など)
  - `ruvo/camera-size`、`ruvo/chart-shapes`、`ruvo/tab-items`、`ruvo/prompt`、`ruvo/operation`、`ruvo/deadline`、`ruvo/media`、`ruvo/messages`
