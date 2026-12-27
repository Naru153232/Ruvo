# コンパイラ

[ruvo-compiler](../crates/ruvo-compiler/src/lib.rs) はプロジェクトのルートと開始ファイルを受け取り、Engine が実行できる関数の一覧、スタイルと素材を返します。型検査は CLI が公式 TypeScript を使って行います。開発中は [型検査プロセス](../crates/ruvo-cli/src/typecheck/worker.cjs) が前回の解析結果を再利用します。

## 変換の順序

1. [依存解決](../crates/ruvo-compiler/src/resolve.rs) で、プロジェクト内の相対パス、組み込み SDK、利用できる ES モジュールを探します。
2. [キーの追加](../crates/ruvo-compiler/src/keys.rs) でコンポーネントと状態宣言を識別し、エントリの default export を起動処理につなぎます。
3. [スクリプト変換](../crates/ruvo-compiler/src/script.rs) で OXC が TSX、型構文と JSX を処理します。import / export は全ホスト共通の関数に変換します。開発時はソースマップで元のファイル位置を伝えます。
4. CSS の構文を Lightning CSS で検査します。通常の CSS は副作用 import、`*.module.css` は default import で使います。条件のないローカルの `@import` は参照先を展開し、エンジンが受け取る順序を維持します。
5. JSON、画像、フォントは default import で参照します。素材には ID を付けてデータを分離します。1 ファイルの上限は 8 MiB です。

## 開発時の API

| メソッド | 戻り値 |
|---|---|
| `Compiler::new(root, entry)` | アプリごとのコンパイラ |
| `with_cache(dir)` | 変換結果を `dir` に保存し、次の起動で再利用するコンパイラ |
| `with_max_threads(n)` | 全変換で使うスレッドの上限を指定したコンパイラ |
| `cache_stats()` | 保存した結果の利用、不採用、保存の回数 |
| `build_all()` | 初回または明示的な全変換の結果 |
| `apply_changes(paths)` | 最後に成功した変換との差。エラー時は前回の成功状態を維持 |
| `snapshot()` | 接続し直した端末に渡すための全件。最初の成功前は None |
| `UpdateSet::into_update(rev)` | 通信で使う通し番号を持った更新 |
| `UpdateSet::bundle_with_options(tree_shaking, minify)` | 固定された関数で構成した配布用 JavaScript |
| `UpdateSet::package(tree_shaking, minify)` | 配布コード `code` と同じモジュール集合から判定した `features`、遅延評価の対象 `lazy_modules` |

SDK は import をたどって必要なモジュールを初回に変換します。以後は変換結果をプロセス内で共有します。保存で参照先が変わると、追加した機能とその依存を転送し、使わなくなったモジュールは削除します。

`with_cache` を指定すると、スクリプトの変換結果をモジュールごとに 1 ファイルで保存します。コンパイラ、ファイルの内容、エントリの指定、import の解決先のどれかが保存時と違う場合や、保存ファイルが壊れている場合は変換し直します。保存先はプロジェクトごとに分け、いつ消しても構いません。容量の上限は既定で 256 MiB、`with_cache_limit(dir, bytes)` で変更できます。[設計判断と測定](decisions/compiler-cache.md) を参照してください。

全変換では、import をたどる前に、同じ深さにあるスクリプトと CSS をまとめて読み込み、変換します。[先行変換](../crates/ruvo-compiler/src/parallel.rs) は 1 スレッドに 4 ファイル以上を割り当てられるときだけスレッドを増やし、CPU の数と 8 の小さいほうを上限にします。`with_max_threads(n)` で上限を変えられ、1 なら並列にしません。評価順と診断の順は、その後の逐次の探索が決めるため、スレッドの数で変わりません。保存後の 1 ファイルの変更は、今までどおり逐次で変換します。

2026 年 12 月 24 日に Linux x86_64 の 4 コアで測った値では、1,000 画面の合成プロジェクトの全変換は 169 ms から 74 ms になりました。ただしスレッドの上限を 1、2、4 にしても 74 ms 前後で変わらず、短くなった理由は並列化ではなく、変換を探索の前にまとめたことでした。その原因と、コアの多い Mac での効果は未確認です。10 画面以下と 1 ファイルの変更では差がありませんでした。

`ruvo` の名前付き import を基本機能と数値補間に分けます。`animate` と `spring` を使わなければ、CSS アニメーションを使う画面でも `ruvo/animation` は不要です。`import * as ui from "ruvo"` や再公開、`import("ruvo")` は全体を残します。アプリでは従来どおり `from "ruvo"` と書けます。

`ruvo/device` の名前付き import は型の消去後に実装単位に分けます。`Platform` の参照だけでは触覚を同梱しません。名前空間や再公開では安全のため全体を残します。[機能を選ぶ仕組み](decisions/features.md) と [変換テスト](../crates/ruvo-compiler/tests/features.rs) を参照してください。

[撮影](api/camera.md) の `Camera` を名前付きで import すると、`nativeFeatures.camera` が有効になります。Android、iOS、macOS が撮影用のネイティブ実装を同梱します。`ruvo/camera-mock` や型だけの利用では無効です。`ruvo/device` の名前空間や再公開から間接的に使う場合は、撮影を含めた実装が対象になります。

[ローカル通知](api/notifications.md) は `ruvo/notifications` を専用の入口にしています。`ruvo/device` の全体、型、テスト用の `ruvo/notification-mock` を読み込んでも、通知を使わない配布用アプリに権限は加わりません。

スクリプトは変換結果が変わったものだけを送信します。依存元の再評価を決めるのは受信側です。CSS の順序や中身が変わるとスタイル一覧を送り直し、削除は ID で通知します。アセットは変更したデータだけを送ります。

## コンポーネントの中の effect と computed

[使い回しの判定](../crates/ruvo-compiler/src/stable.rs) は、コンポーネント直下に書いた `effect(関数)` と `const 名前 = computed(関数)` を調べます。関数が参照するのが、ファイル直下の値、グローバル、関数自身の中の変数、同じコンポーネントの `const 名前 = state(...)`、使い回すと決めた `computed` だけなら、呼び出しに通し番号のキーを足します。SDK はキーのあるものを最初の描画で 1 回だけ作り、関係のない再描画では購読もキャッシュも保ちます。

属性、`useState` の値、そのほかのローカル変数、`this` を参照する関数にはキーを足しません。これらは今までどおり描画のたびに作り直します。条件分岐やループの中の呼び出しも対象外です。ファイルを編集して保存したときは、キーがあっても作り直します。

## 必要になったときに評価する

[和の色見本](../examples/device/src/App.tsx) は「数値を見る」を押して初めて [色の変換](../examples/device/src/values.ts) を読み込みます。関数の中では次のように書けます。

```ts
/** 選んだ色の RGB 値を表示する。 */
async function rgb(code: string): Promise<string> {
	const { values } = await import("./values");
	return values(code).rgb;
}
```

初回の呼び出し元の処理が終わった後、同梱した関数を評価します。同じファイルを複数回読み込んでも評価は一度です。例外は Promise の失敗として受け取ります。失敗した版の同じ呼び出しは再度失敗し、開発中に修正を保存すると新しい版を試せます。

`ruvo inspect --root examples/device --json` の `lazyModules` で対象を確認できます。別の静的な参照からも読み込まれるファイルは含みません。必要なネイティブ機能は遅延先の依存も含めて判定します。CSS と素材は最初に用意し、JS もすべて同梱します。[設計判断](decisions/lazy.md) に更新中の振る舞いを記載しました。

## 固定の JSX を調べる

`ruvo inspect --root examples/counter --json` の `ui` は、到達した TSX / JSX ごとに記述中の要素数を返します。カウンターの `src/App.tsx` は固定 2、うち末端 2、動的 6 です。ループや条件による実行回数は含みません。

- `staticElements` は、`View`、`Text`、`Button`、`Image` の名前付き import とその別名、対応する小文字のタグのうち、属性と子孫が固定のものです。文字、数、真偽値、`null` などのリテラルを認識します。
- `staticLeaves` は固定要素のうち子要素を持たず、子の記述が最大一つのものです。
- `dynamicElements` はそれ以外です。入力欄、独自コンポーネント、イベント、展開、変数の参照、オブジェクトを含みます。フラグメント自体は数えません。

`Compiler::ui_summary()` は最後に変換が成功した依存グラフの集計を返します。実行時には [SDK が実際の値を照合](decisions/static-ui.md) するため、動的な式が前回と同じ文字を返した場合も再利用できます。

## CommonJS のファイル

`import` も `export` もなく、宣言のない `require`、`module`、`exports` を使うファイルは CommonJS として読み込みます。npm パッケージの入口は ES モジュールを優先し、なければ `exports` の `require` 条件や `main` を使います。拡張子 `.cjs` も読み込めます。

- 文字列をそのまま書いた `require("x")` だけをビルド時に解決します。変数や式を渡す `require` は残し、呼ばれたときに例外になります。
- `import value from` は `module.exports` を受け取ります。`__esModule` の印があるときはその `default` です。名前付きの import は、評価が終わった時点の `module.exports` のキーから読みます。
- CommonJS から ES モジュールを `require` すると、公開名と `__esModule` を持つオブジェクトを受け取ります。JSON、素材、CSS Modules は値そのものです。通常の CSS は `require` では読み込めません。
- ファイルは strict モードで評価します。パッケージのコードが宣言なしで使う `Buffer`、`process`、`global` と、`fetch` などブラウザ標準の値は、[使うファイルの前にだけ](../crates/ruvo-compiler/src/globals.rs)読み込む文を足します。Node.js の組み込みモジュールの扱いと、`package.json` の `browser` は [npm ライブラリ](use/npm-libraries.md) にまとめています。`process.env.NODE_ENV` だけは、npm パッケージの中で `"production"` に置き換えます。
- `try` の中の `require` が見付からないときは、ビルドを止めず、呼ばれたときに例外になります。
- default だけを公開する ES モジュールを `require` すると、関数の場合はその値を直接受け取ります。

## アイコンのパッケージ

[npm のアイコン](use/icon-libraries.md) を読むため、npm パッケージの中では次のように扱います。

- `react`、`preact`、`solid-js` の import を、SDK の `ruvo/react` と `ruvo/solid` に向けます。アイコンの描画に要る関数だけを持つ小さな実装です。
- `"sideEffects": false` のパッケージでは、名前付きの import を、その名前を定義したファイルへ直接つなぎます。間の一覧ファイルは読み込みません。
- 一つのファイルに多くの絵柄を並べたものは、使う名前の定義と、それが参照する文だけを取り出します。取り出したモジュールの id は `…/index.mjs?export=FaBeer` の形です。
- `window` と `document` は、Web でも `undefined` になります。
- この対応はビルドと実行をしていません。

## 制限

- `import.meta` とトップレベルの await には対応していません。
- デコレーター、`accessor` フィールド、`using` と `await using` は、動かない JavaScript エンジンがあるため変換時のエラーにします。
- `import()` に指定できるのはビルド時に解決できる文字列リテラル一つです。変数、テンプレート文字列、URL、追加のオプションは使えません。通常の CSS は静的 import で読み込みます。内部の `__importAsync` は名前に使わないでください。
- Node.js や DOM の機能を必要とする npm パッケージがネイティブホストで動く保証はありません。
- CSS の `url()` は、CSS ファイルからの相対パスを素材の id (`ruvo-asset:<id>`) に置き換え、指した画像やフォントを素材として一緒に送ります。`./` のない指定も相対パスです。`data:`、`https:` などは書き換えません。`/` で始まる指定、エスケープを含む指定、素材でないファイルは診断になります。`?` と `#` から後ろは無視します。背景画像を描くかどうかは Engine とホストによります。この対応はテストと実行をしていません。
- 未使用コードの削除は、`"sideEffects": false` の npm パッケージと、npm パッケージの開発用の分岐を除いてモジュール単位です。型検査と変換は別の処理なので、型検査を通過しても未対応の構文は変換エラーになる場合があります。

[変換テスト](../crates/ruvo-compiler/tests/compile.rs) ・ [境界のテスト](../crates/ruvo-compiler/tests/boundaries.rs) ・ [設定](api/configuration.md)
