# Rust Engine

[Engine](../crates/ruvo-engine/src/engine.rs) は、一つのアプリの UI ツリー、JS 実行環境、入力、文字、スタイル、画像と描画命令を保持します。OS のウィンドウはホストが所有します。

| 入口 | 処理 |
|---|---|
| `Engine::new` | 開発接続から更新を受け取る空のアプリを作る |
| `Engine::from_files` / `from_package` | 同梱ファイルまたは登録済みの関数から開始する |
| `apply_update` | 素材、スタイル、モジュールを更新し、適用結果やエラーを通知する |
| `handle` | ウィンドウの大きさ、入力、時刻、画像の読み込み完了などを反映する |
| `frame` | 次のフレームを進め、ホストが描画する Scene を返す |
| `semantics` / `accessibility_activate` | 読み上げ対象を取得し、操作可能なノードを有効化する |

## データの流れ

1. [script.rs](../crates/ruvo-engine/src/script.rs) は JS の呼び出し結果を受け取り、操作、ログ、エラーを分けます。[tree.rs](../crates/ruvo-engine/src/tree.rs) が要素、親子関係とテキストを保持します。
2. [CSS](../crates/ruvo-engine/src/css) がプロパティを計算します。[restyle.rs](../crates/ruvo-engine/src/restyle.rs) は再計算の必要な要素を扱い、[motion.rs](../crates/ruvo-engine/src/motion.rs) が時刻から表示する値を決めます。
3. [レイアウト](../crates/ruvo-engine/src/layout.rs) は制約と文字の計測結果から領域を決めます。[描画](../crates/ruvo-engine/src/paint.rs) は背景、境界、影、文字、画像、クリップと変形の命令を作ります。 子を再帰でたどるため、根から 256 段を超える要素は[スタイルの計算](../crates/ruvo-engine/src/restyle.rs)で非表示にします。
4. [当たり判定](../crates/ruvo-engine/src/hit.rs) と [入力](../crates/ruvo-engine/src/input.rs) が操作先を決めます。[同時に押した指](../crates/ruvo-engine/tests/multitouch.rs) ごとに座標と押下先を記録し、どれかが押している要素と祖先に `:active` を適用します。テキストの選択と変換には [編集処理](../crates/ruvo-engine/src/edit.rs) を使います。
5. [支援技術向けの一覧](../crates/ruvo-engine/src/semantics.rs) はラベル、役割、表示領域と状態を返します。非表示や `aria-hidden` の要素は除外し、パスワード入力の値は公開しません。 `role` と `aria-*` の扱いは「[支援技術に伝える役割と状態](#支援技術に伝える役割と状態)」に示します。

## 計算し直す範囲

- スタイルシートが変わったときは、前後の[ルールの並び](../crates/ruvo-engine/src/css/cascade.rs)を比べ、変わったルールのセレクターに一致する要素だけを計算し直します。結果が変わった要素の子へ、継承による変化を伝えます。キーフレーム、画面の大きさ、OS の設定が変わったときは全体を計算し直します。
- 文字の色、`cursor`、`pointer-events`、`user-select`、`visibility` だけの変化では、レイアウトをやり直しません。段落の色が 1 つなら、覚えている配置を使って色だけを替えます。段落の途中で色が違うときは、その段落を並べ直します。
- 背景色など、[描画だけの値](../crates/ruvo-engine/src/css/style/paint.rs)の変化でもレイアウトをやり直しません。

この範囲の絞り込みは、ソースの差分だけで確かめました。ビルド、テスト、測定は行っていません。

## 置き換えられる部分

JS 実行、フォント、最終的な描画先、OS との通信は [Platform](platform-abstraction.md) の境界にあります。文字の字形が決まっている環境では Glyphs 命令、ブラウザの文字描画に渡す場合は Text 命令を使えます。現時点でネイティブの描画は CPU を使用します。

[テスト](../crates/ruvo-engine/tests) ・ [CSS 対応状況](css-compatibility.md) ・ [性能上の課題](performance.md)

## 支援技術に伝える役割と状態

どの要素にも `role` を付けられます。名前と意味は WAI-ARIA に合わせます。

| 分類 | 役割 | 動作 |
|---|---|---|
| 押せる | `button`、`link`、`checkbox`、`radio`、`switch`、`tab`、`menuitem`、`combobox`、`treeitem` | Tab で移動し、Enter、空白、支援技術の操作でクリックになります |
| 調整できる | `slider` | Tab で移動します。支援技術の増減は `ArrowUp` と `ArrowDown` のキー操作になります |
| 表示だけ | `heading`、`img`、`progressbar` | 操作は受け取りません |
| 自動で読む | `alert`、`status` | 中の要素に `aria-live` の `assertive`、`polite` と同じ指定をします |

`list` などの入れ物や知らない役割では、中の要素だけを公開します。`none` と `presentation` は画像を読み上げから外します。標準の `button` を操作できない役割に変えることと、`input` の役割を変えることはできません。

状態には `aria-checked`（または `checked`）、`aria-pressed`、`aria-selected`、`aria-expanded`、`aria-disabled`、`aria-level`、`aria-valuemin`、`aria-valuemax`、`aria-valuenow`、`aria-valuetext`、`aria-description` を使います。`aria-disabled` は読み上げだけを変えるので、操作も止めるときは `disabled` を使います。

ボタンやタブなど、ほかの役割の中に置いた部品は、WAI-ARIA と同じく公開しません。閉じるボタン付きのタブでは、2つを並べて置いてください。見出し、リンク、段落の中のボタンやリンクは、外側の要素の後に個別に公開します。`treeitem` は入れ子にせず、`aria-level` を付けて平らに並べてください。段落の一部になった `link` は自分の枠を持たないので、位置は段落全体になります。

## 文字サイズとコントラストの設定

ホストはOSの設定を [`Viewport`](../crates/ruvo-platform/src/host.rs) の `font_scale` と `high_contrast` で渡します。起動中に変わったときも、ほかの値と同じ `Event::Viewport` で渡します。

- `font_scale` は、`px` を含むすべての `font-size`、`line-height`、`letter-spacing` に、文字を並べる直前に1回だけ掛けます。余白や幅の `em` と `rem` には影響しません。高さを固定した部品では大きな文字がはみ出すので、`min-height` を使ってください。
- `high_contrast` は CSS の `prefers-contrast: more` になります。色は自動では変えません。
- `fold` は折りたたみ端末の折り目です。ウィンドウを横切る折り目がなければ `None` を渡します。
- アプリには `viewport` イベントの `fold`、`fontScale`、`highContrast` として届きます。
