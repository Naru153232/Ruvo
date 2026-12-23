# 依存関係

依存を足すときは、理由とコストをここに記録する。

## velix-compiler

| 依存 | 用途 | コスト |
|---|---|---|
| oxc / oxc_codegen 0.155 | TypeScript・TSX の解析、変換、ソースマップ。自作しないため。 | Rust 1.97 以上が必要。初回ビルドの大部分を占める。開発マシンでの compiler のみで、アプリには入らない。 |
| lightningcss 1.0.0-alpha | CSS の構文検査と行・列の報告。 | alpha 版。検査にしか使わないので差し替えられる。 |
| serde_json | JSON import の構文検査と行・列の報告。 | workspace で既に使っている。開発マシンのみ。 |
| tempfile(開発時のみ) | テスト用の一時プロジェクト。 | テストのみ。 |

## packages/velix

実行時の npm 依存はない。開発時のみ `typescript` と `@types/node` を型検査に使う。

## Engineとホストの共有クレート

間接依存は、Linux向けに `cargo tree -e normal` で数えた、重複を除く個数。

| 依存 | 使う場所と目的 | 採用した理由 | ライセンス | 間接依存 | 置き換え |
|---|---|---|---|---|---|
| serde 1 / serde_json 1 | velix-protocol、velix-engine: 通信とJSとの受け渡し | JSONの正しい処理を自作しないため | MIT / Apache-2.0 | 少数 | 通信形式を変えれば可能 |
| base64 0.22 | velix-protocol: アセットのバイト列をJSONに入れる | 小さく、依存がない | MIT / Apache-2.0 | 0 | 容易 |
| cssparser 0.38 | velix-engine: CSSの字句解析 | エスケープや文字コードなど、字句の細かい規則を正しく扱うため。セレクター、カスケード、値は自作 | **MPL-2.0** | 4 | `css` モジュールの中だけで使うので可能 |
| parley 0.14 | velix-text-parley: 文字の整形、折り返し、OSのフォントの検索 | 多言語の整形と改行は自作しない方針のため | MIT / Apache-2.0 | 55 | `TextSystem` の実装を替えれば可能 |
| vello_cpu 0.5 / glifo 0.6 | velix-render-cpu: 図形と文字の塗り | GPUのない環境でも同じ結果になる。`unsafe` なしで使える | MIT / Apache-2.0 | 48 | 描画命令を受け取るだけなので可能 |
| rquickjs 0.15(QuickJS-ng) | velix-js-quickjs: OSにJavaScriptCoreがない環境のJS | 小さく、CIと全OSで同じように動く | MIT | 6(C言語のビルドが必要) | `JsEngine` の実装を替えれば可能 |
| tungstenite 0.30 | velix-dev-client: 開発サーバーとの接続 | 同期APIで、非同期ランタイムが要らない | MIT / Apache-2.0 | 26 | 可能。リリースするアプリには入らない |
| objc2 0.6 / objc2-app-kit 0.3 など、block2、dispatch2 | velix-shell-macos: AppKit、CoreGraphics、QuartzCoreの呼び出し | 参照の寿命とメインスレッドの条件を型で確かめられる。生のメッセージ送信より `unsafe` が減る | MIT(一部は Zlib / Apache-2.0 との選択) | 少数。OSのフレームワークへの宣言だけで、実行時のライブラリは増えない | ホストの中だけで使うので可能 |
| png 0.18 | velix-shell-headless: 画面の保存と画像の読み込み | 純粋なRustで小さい | MIT / Apache-2.0 | 9 | 可能。CIと開発だけで使う |

- **容量**: 上のすべてを含むヘッドレスホストは、Linux x86_64のリリースビルドで約8.3 MB(シンボルを含む)。
  依存ごとの内訳は測っていない。
- **メモリ**: 400×500、倍率2でカウンターを描いて終わるまでの、同じ実行ファイルの最大常駐メモリは約16 MB。
  ほかのOSと長時間の実行では測っていない。
- **MPL-2.0**: cssparserと、それが使うdtoa-shortが該当する。変更せずに使う限り、Velix側のソースの公開義務は
  生じないが、配布物に著作権表示とソースの入手先を載せる必要がある。

## velix-shell-web

| 依存 | 用途 | コスト |
|---|---|---|
| ttf-parser 0.25 | フォントに含まれる書体の名前、太さ、傾きを読む。ブラウザはこれらを教えず、他のホストと同じ名前を CSS に書けるようにするため。 | 実行時の依存なし。`FontFile` の中だけで使う。 |
| unicode-linebreak 0.1 | UAX #14 の改行位置。日本語の禁則を含む。ブラウザは JS から使える同等の機能を持たない。 | 実行時の依存なし。表が wasm に入る。 |
| unicode-segmentation 1 | 合成文字や絵文字の途中でキャレットと省略を止めないため。 | 実行時の依存なし。表が wasm に入る。 |

## iOSホスト

| 依存 | 使う場所と目的 | 採用した理由 | ライセンス | 間接依存 | 置き換え |
|---|---|---|---|---|---|
| objc2 0.6 / objc2-foundation、-ui-kit、-quartz-core、-core-graphics、-core-foundation 0.3 | velix-shell-ios: UIKitなどOSの機能の呼び出し | SwiftやXcodeプロジェクトを足さず、cargoだけでビルドできる。型とスレッドの条件をコンパイラーが確かめるので `unsafe` が減る | MIT(objc2)、Zlib / Apache-2.0 / MIT(ほか) | 同じ配布元の10個ほど | `src/ios/` の中だけで使うので可能 |
| block2 0.6 / dispatch2 0.3 | velix-shell-ios: タイマーの処理と、通信スレッドからメインスレッドへの受け渡し | 上と同じ配布元で、objc2-foundationなども使う | MIT、Zlib / Apache-2.0 / MIT | 0 | 可能 |

## Androidホスト

| 依存 | 使う場所と目的 | 採用した理由 | ライセンス | 間接依存 | 置き換え |
|---|---|---|---|---|---|
| jni 0.22 | velix-shell-android: Javaとの受け渡し | 参照の寿命、例外、panicの扱いを型で守り、手書きの `unsafe` を減らすため | MIT / Apache-2.0 | 18 | `bridge.rs` の中だけで使うので可能 |
| tempfile 3 | velix-shell-android、velix-android-package: テストの作業場所 | 失敗しても片付くため | MIT / Apache-2.0 | テストだけで使う | 容易 |

描画面とlogcatは、NDKの公開APIを `window.rs` で直接宣言して使う。JavaのライブラリとGradleは使わない。
APKの作成には、開発者の環境にあるAndroid SDK、NDK、JDKを使う。
