# Suspense は合図を投げて作り直す

## 決定

- 読み込みを待つ部品は `Suspended` を投げ、一番近い `Suspense` がその評価の操作を取り消して `fallback` を表示する。仕組みは `ErrorBoundary` と同じ位置に置き、`ErrorBoundary` は合図を素通しする。
- Promise は扱わない。合図は完了を知らせる状態を読む関数を持ち、`Suspense` がその状態に依存して描き直す。
- まだ表示していない部品の state は残らないため、読み込みの結果は部品の外(`createResource`、`lazy`)か上の部品(`useResource`)に置く。
- `lazy()` は既存の [遅延評価](lazy.md) を使う。配布ファイルは分けない。

## 見直す条件

表示中の子を隠して state を保つ必要が出た場合は、隠す要素を Engine に追加する。
