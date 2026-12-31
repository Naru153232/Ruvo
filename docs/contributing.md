# Ruvo の開発と検証

[開発ルール](../AGENTS.md)、[規約](coding-style.md)、[設計](architecture.md) と変更対象のテストを確認します。プロジェクトのルートを作業場所にし、手元の既存変更を残してください。

## 初回

[対象環境の準備](getting-started/README.md) に加え、Rust の rustfmt と Clippy を用意してください。テストは SDK の開発用依存を使用します。

```sh
rustup component add rustfmt clippy
npm ci --prefix packages/ruvo
scripts/verify.sh
```

`scripts/` の TypeScript は Node.js 22.6 以上の `--experimental-strip-types` で直接実行します。
実行時には型を検査しないため、変更後は次の型検査を通します。`scripts/verify.sh` にも含まれます。

```sh
packages/ruvo/node_modules/.bin/tsc -p scripts/tsconfig.json
```

`scripts/web/` の 2 ファイルはブラウザが直接読み込む検査用の代役のため、JavaScript のままです。

`verify.sh` は整形、Clippy、Rust ワークスペース、Node.js が必要な追加テスト、ロックファイルと文書の照合、SDK・Web の型とテストを確認します。さらにリリース用 CLI と headless を作成し、サンプルとガイドのコードを実行します。カウンターの画像は同じ環境で複数回保存し、値が同じときの一致と、値を変えたときの違いを検査します。既存プロジェクトを検証用に書き換えることはありません。

### 変更直後の簡易検査

`sh scripts/verify-quick.sh` は整形、Clippy、ガラスの描画とグループ化、タイマー、保存、ダイアログ、再接続、CPU 描画の単体試験、スクロール中の画素比較、配布機能の選択とパッケージの解決、SDK の型とテスト、Web の Node.js テストを実行します。途中で失敗しても次へ進み、最後に失敗した検査を列挙して終了コード 1 を返します。端末やブラウザを起動しません。提出前の全体確認には引き続き `scripts/verify.sh` を使います。

## ホストと成果物

必要な環境だけを指定できます。対象の SDK はあらかじめ準備してください。

```sh
scripts/verify-packages.sh web
scripts/verify-packages.sh web macos ios android
RUVO_OPTIMIZE=size scripts/verify-packages.sh web macos ios android
RUVO_OPTIMIZE=speed scripts/verify-packages.sh web macos ios android
```

この検証は一時プロジェクトを作り、終了時に削除します。ホストのキャッシュは再利用します。Web は WASM の入出力と同梱 JS、Apple は署名と素材、Android は署名、ZIP の整列、実行用ファイルと権限を検証します。

```sh
cargo clippy --locked -p ruvo-shell-ios --target aarch64-apple-ios-sim -- -D warnings
cargo clippy --locked -p ruvo-shell-ios --target aarch64-apple-ios-sim --no-default-features --features packaged -- -D warnings
cargo test --locked -p ruvo-shell-android --no-default-features --features packaged --test jni
cargo test --locked -p ruvo-shell-android --no-default-features --features packaged,location --test jni
node --experimental-strip-types scripts/verify-android-location.ts target/release/ruvo "$ANDROID_BUILD_TOOLS"
cargo test --locked -p ruvo-cli --bin ruvo connect_to_avd -- --ignored
```

最後の検査には利用可能な Android 仮想端末が必要です。JDK がない環境では JNI の検査が省略されるため、出力も確認してください。反復更新とメモリの検査は [ベンチマーク](benchmarks.md) に従い、JS エンジンごとにプロセスを分けます。

`ANDROID_BUILD_TOOLS` は `apksigner`、`aapt2`、`zipalign` を含むディレクトリです。位置の検査は一時プロジェクトで 4 種類の APK を作り、権限と同梱クラスを確認します。

仮想端末でのタップ、入力、回転、戻る操作、設定の復元は [モバイルの統合テスト](mobile-testing.md) を参照してください。

## 画面を使った確認

1. `examples/counter` を一時フォルダにコピーして移動します。
2. `ruvo dev macos web` を起動し、「＋」「−」「リセット」で表示値を確かめます。キーボードでフォーカスを移動し、別の大きさでも内容を操作できるか確認します。
3. 値を変えてから CSS の色と TSX の見出しを順に変えます。値、更新番号、変更対象を確認します。アプリファイルの保存時に Cargo は起動しません。
4. `src/App.tsx` に一時的に `const invalid: number = "例";` を加え、診断にファイルと場所が出るか確認します。最後に正常だった画面の操作、修正後の表示と状態を確認します。
5. 準備した端末でも同じ変更を試します。回転、入力、背面への移動と復帰、終了時の接続解放を確認し、実施できなかった条件を記録します。
6. CLI を Ctrl+C で止め、同梱版を単独で起動します。開発中と同じ操作ができるか確認します。

## 自動テスト (GitHub Actions)

PR では `.github/workflows/pull-request.yml` が Linux で `sh scripts/verify-pr.sh` を実行します。
検証スクリプト、SDK と Web の型とテスト、コンパイラの配布機能選択と npm のモジュール分割、
CLI の単体試験、配布テストのコンパイル、
更新時の引数と `package.json` の編集を確認します。新しいコミットが届くと同じ PR の古い実行を取り消します。
`main` の更新だけでは起動しません。

簡易検証と標準検証でも、独立した検査を続けて失敗した名前を最後にまとめます。
CLI のビルドや headless の準備が失敗したときは、その成果物に依存する検査を止めます。

負荷の大きい次の検査は Actions の画面から手動で実行します。
`.github/workflows/verify.yml` は、秘密の値を使わず読み取り権限だけで次を実行します。公開と署名はしません。

| チェック名 | 内容 |
|---|---|
| `standard (Linux)` | `sh scripts/verify.sh`。架空の値による混入の検査を含みます |
| `desktop (Linux)` | `verify-desktop-services.ts` と `verify-photos-hosts.ts` |
| `native (macos-latest)`、`native (windows-latest)` | Clippy と Rust のテスト |

`.github/workflows/rust-minimum.yml` は、通常依存の Rust の下限版を調べます。

外部 Action は公式リポジトリのリリースタグが指す 40 桁のコミット SHA に固定します。更新時はリリースの内容と現行 SHA からの差分を確認し、同じ Action を使う全箇所で SHA と版のコメントを一緒に変更します。

手動の検査は必須チェックに指定しません。端末、ブラウザ、ストアが必要な検査は
含みません (`scripts/verify.sh` の末尾を参照)。

## 変更を提出する前に

- 新しい挙動と不具合の再現をテストに加えます。Rust の整形には `cargo fmt --all` を使います。
- 依存を変更した場合は [採用理由](../DEPENDENCIES.md) と `node --experimental-strip-types scripts/dependencies.ts` の出力を更新します。更新が要るかの確認と、次に見直す条件は [更新手順](../DEPENDENCIES.md#更新手順)にあります。API の影響は [変更履歴](changelog.md) とガイドに残します。
- `git diff --check` と `git status --short` を確認し、成果物、秘密情報、個人の設定を含めずに変更を機能ごとに分けます。重要な判断は [設計記録](decisions/README.md) に記載します。
- 速度の主張には再現手順、測定条件、回数、分布を添えます。未検証の環境と既知の制限は [対応表](platform-support.md) に記載します。
