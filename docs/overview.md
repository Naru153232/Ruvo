# ソースを読む順序

[アーキテクチャ](../ARCHITECTURE.md) に全体のデータの流れと所有者を示します。カウンターが動くところを追うには次の順が便利です。

1. [アプリ本体](../examples/counter/src/App.tsx) で `count.value` が変更される箇所を確認します。
2. [コンパイラ](compiler.md) で default export が SDK の起動処理に接続される経路を確認します。
3. [SDK](runtime-sdk.md) の `dispatch`、`batch` と `flush` でイベントから UI の差分操作までを追います。
4. [Rust Engine](rust-engine.md) でツリー、スタイル、配置、描画命令、入力処理を確認します。
5. [各ホスト](platform-abstraction.md) が実際に命令を描いている場所をたどります。

ファイル保存時の処理は [開発中の更新](dev-update-flow.md) に、対象環境ごとの準備は [導入手順](getting-started/README.md) にあります。
