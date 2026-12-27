# OS ごとの確認手順

どの OS でも、コンパイル、起動、画面操作、配布版の起動を分けて記録します。結果は [確認記録](verification.md) に、対象のコミット、OS と版、機種、成功、失敗、未実施の理由を書き、[対応状況](platform-support.md) に反映します。テスト用のアプリとテストの値だけを使い、個人の端末の設定と本番の署名鍵は使いません。

## 共通の操作と期待する結果

`examples/counter` の一時コピーを使います。

| 操作 | 期待する結果 |
|---|---|
| `ruvo dev <対象>` | ウィンドウか画面が開き、端末に `frame drawn` が出る |
| 「＋」を 2 回、「−」を 1 回、「リセット」 | 2、1、0 になる |
| 見出しを日本語に変えて保存 | 値を保ったまま表示が変わり、文字が欠けない |
| `const bad: number = "x";` を加えて保存 | `TS2322` が表示され、直前の画面が残る |
| 元に戻して保存 | 診断が消える |
| ウィンドウの大きさを変える、端末を回転する | 中央の配置が追従し、値が残る |
| 閉じる | `ruvo dev` の端末に終了が出る |
| `ruvo build <対象>` の配布版を起動 | 開発サーバーを止めても同じ操作ができる |

## 値と秘密の扱い

| 調べること | 期待する結果 |
|---|---|
| 公開する設定 (`publicEnv`) と開発専用の値 | 登録した公開値だけが読め、`.env.local` の値は配布版に入らない。この機能が対象の版にない場合は「未実装」と記録する |
| `SecureStorage.isAvailable()` | Android、iOS、macOS は `true`。Web、ヘッドレス、Linux、Windows は `false` |
| 架空の値の保存、読み出し、削除 | 対応する OS では成功し、削除後は `null` |
| 非対応の環境と拒否された場合 | 例外になり、`localStorage`、`Storage`、ファイルに値が残らない |

## スクリプト

| 対象 | 前提 | コマンド | ログ |
|---|---|---|---|
| Android | SDK、起動済みの検査用 AVD | `node --experimental-strip-types scripts/verify-android.ts <serial>` | 端末に出力。詳しくは `adb logcat` |
| iOS | Xcode、XcodeGen | `node --experimental-strip-types scripts/verify-ios.ts` | `.xcresult` と端末の出力 ([詳細](mobile-testing.md)) |
| Linux の開発版 | X11 の画面、ウィンドウマネージャー、xdotool、ImageMagick | `node --experimental-strip-types scripts/verify-linux-ui.ts target/release/ruvo` | 終了時に表示するフォルダーの `dev.log` と画像 |
| Linux の配布版 | `ruvo build linux` | `node --experimental-strip-types scripts/verify-linux.ts dist/linux --window` | 端末の出力 |
| Windows の操作部品 (Linux 上) | X11 の画面、ウィンドウマネージャー、Wine、xdotool、ImageMagick、`x86_64-pc-windows-gnu` 向けにビルドした `ruvo-shell-windows` | `node --experimental-strip-types scripts/verify-windows-controls.ts target/release/ruvo target/x86_64-pc-windows-gnu/debug/ruvo-shell-windows.exe` | 終了時に表示するフォルダーの `dev.log` と画像 |
| Web の配布版 | `ruvo build web` | `node --experimental-strip-types scripts/verify-web.ts dist/web` の後、HTTP で配信してブラウザで操作 | ブラウザの開発者ツール |

## 手で確認する環境

**Windows** は Windows 10 か 11、Visual Studio の C++ ビルドツール、Rust、Node.js が要ります。`ruvo doctor windows`、`ruvo dev windows`、`ruvo build windows` の順に実行し、共通の操作を行います。日本語入力の変換と確定、ナレーターでのボタンの読み上げも調べます。配布版は `scripts/verify-windows.ts dist/windows --window` で検査します。ログは `ruvo dev` を実行した端末の出力を保存します。

**実機** (iPhone、Android) は、個人用でない検査用の端末と開発用の署名が要ります。Ruvo に実機へ直接入れるコマンドはないため、iOS は `ruvo build ios --release` の IPA を TestFlight で、Android は AAB を内部テストで配ります。共通の操作、回転、背面からの復帰、日本語キーボードでの候補の選択を調べます。ログは Xcode の Devices and Simulators か `adb logcat` で取り、端末 ID と個人の値を消してから共有します。

**macOS の実際のウィンドウ** は、対象のウィンドウを手前に出して共通の操作を行います。キーチェーンへの書き込みを伴う確認は、検査用のユーザーで行います。
