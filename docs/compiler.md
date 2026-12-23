# Compiler

> 状態: 実装あり（PR #3、#4、main には未統合）。モックホストでのテストまで。実際のエンジンと JavaScriptCore との結合は未確認です。

## 実装されたこと（PR #3、#4）

- TS と TSX のコンパイルに oxc、CSS の検査に lightningcss を使う
- `Compiler::new(root, entry)`、`build_all()`、`apply_changes(paths)`、`snapshot()`
- 診断はファイル、行、列つき
- `state()` と `useState()` を変数名とコンポーネントの印で区別し、再評価のあとも値を残す
- CSS Modules、CSS の `@import`、npm パッケージ（ES モジュールのみ。CommonJS はエラー）、JSON、画像とフォント（png、jpg、webp、gif、svg、ttf、otf。8 MiB まで）

未実装: 動的な `import()`、CSS の `url()`、SVG の描画（送るが、エンジン側は未対応）。

## 役割

Velix Compiler は、TypeScript、TSX、CSS を Engine が読める形に変換します。出力は全プラットフォーム共通です。

Compiler は `crates/velix-compiler` に置きます。v0 の `velix-transform` から名前を変えました。

## 仕様書での担当範囲

仕様書 20 章では、Compiler が次を担当します。

- TypeScript の解析、TSX の変換、CSS の解析と最適化
- モジュール解決、依存関係の解析
- 静的 UI と動的 UI の特定、使用機能の特定
- 未使用コードの削除、アセットの最適化
- コードの生成、ソースマップの生成

使っていない機能（たとえばカメラ）は、リリースアプリに含めないようにします。Rust 側も Cargo features を使います。

## 公開 API（予定）

```text
Compiler::new(root, entry)     プロジェクトのルートと起点のファイルを指定して作成する
build_all()   -> UpdateSet     すべてのモジュールを変換する（初回、再接続時）
apply_changes(paths) -> UpdateSet
                               変更されたファイルだけを変換する（開発中）
```

`UpdateSet` は、後述の `update` メッセージから `rev` を除いたものです。

## 変換の出力

- **モジュール**: ES モジュールの形にします。相対 import は、プロジェクトルートからの相対パス（id）に解決済みにします。
- **CSS**: CSS の import はモジュールに残さず、`styles` として分けて送ります。
- **SDK**: `velix` と `velix/jsx-runtime` は SDK の JS を、同じ id のモジュールとして送ります。
- **診断**: エラーには、ファイル、行、列の情報を付けます。

## id の決め方

id はプロジェクトルートからの POSIX 形式の相対パスです（例: `src/App.tsx`）。Windows でも `/` を使います。

## 状態保持のためのキー

ホットリロードで `state` の値を引き継ぐため、Compiler は各モジュールに安定したキーを付けます。キーにはモジュールの id と宣言の位置などを使います。形は Compiler・SDK 担当が決め、Engine 担当に伝えます。

## 開発中の変換

開発中は、変更されたファイルだけを変換します。`apply_changes` は、変更されたモジュールと、そのモジュールに依存している側のモジュールを含めて返す予定です。詳しくは [開発中の更新の流れ](dev-update-flow.md) を参照してください。

## 関連ページ

- [Runtime と SDK](runtime-sdk.md)
- [開発中の更新の流れ](dev-update-flow.md)
