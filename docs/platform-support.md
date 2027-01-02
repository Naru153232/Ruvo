# 環境別の対応状況

このページを対応状況の基準にします。README やガイドと食い違う場合は、ここを優先して直してください。環境の準備は [導入ガイド](getting-started/README.md)、確認の手順は [OS ごとの確認手順](os-checks.md)、日付と版ごとの記録は [確認記録](verification.md) にあります。

## 確認の段階

| 段階 | 意味 |
|---|---|
| 実装 | コードがある。動くとは限らない |
| ビルド | 対象向けのコンパイルに成功した |
| 画面 | 仮想端末、シミュレーター、この OS 上のウィンドウかブラウザで操作した |
| 実機 | 物理的な端末で操作した |
| ストア提出 | 本物の署名で提出し、ストアが受け付けた |

2026-12-26 時点の状態です (版は下の表の右端)。その後の版で加えた変更は、この表の確認に含まれません。「済」はカウンターなどの基本の操作についての結果で、すべての部品と API を確かめたという意味ではありません。

| 対象 | 実装 | ビルド | 画面 | 実機 | ストア提出 | 確認した版 |
|---|---|---|---|---|---|---|
| macOS | 済 | 済 | 一部 (配布版の起動と終了、開発版の更新と復旧) | 開発に使う Mac の 1 台 | 未確認 | 0.1.14 (`33a5a219`) |
| iOS | 済 | 済 (シミュレーター向け) | 済 (シミュレーター。撮影の検査は失敗) | 未確認 | 未確認 | 0.1.14 (`33a5a219`、`8dd29d6c`) |
| Android | 済 | 済 | 済 (エミュレーター) | 未確認 | 未確認 | 0.1.14 (`33a5a219`) |
| Web | 済 | 済 | 済 (Chromium) | スマートフォンは未確認 | 対象外 | 0.1.14 (`23de4d8`) |
| Linux | 済 | 済 (x86_64) | 済 (仮想の X11 画面。Wayland は起動だけ) | 未確認 | 対象外 | 0.1.14 (`23de4d8`、`8b947768`) |
| Windows | 済 | クロスコンパイルだけ (mingw) | 未確認 | 未確認 | 未確認 | 0.1.14 (`23de4d8`) |
| headless | 済 | 済 | 対象外 (PNG と検査コマンドで確認) | 対象外 | 対象外 | 0.1.14 (`23de4d8`) |

## 確認した内容と残り

過去の版 (0.1.0、iOS 27.2、Android API 37) で確かめた内容を含みます。版ごとの条件は [確認記録](verification.md) を参照してください。

| 対象 | 実行環境・描画 | 動作を確認した内容 | 未検証・制限 |
|---|---|---|---|
| macOS | Apple Silicon、AppKit、JavaScriptCore、CPU 描画と Core Graphics | Hello Ruvo、カウンター、日本語、ボタン、キーボード、状態を保った更新、診断からの復旧、ウインドウの拡大と復元、終了、単独起動 | Intel、複数ウインドウ、異なる倍率の画面間の移動、IME の候補位置 |
| iOS | Apple Silicon 上の iPhone 18 Pro シミュレーター、iOS 27.2、UIKit、JavaScriptCore | インストール、起動、画面の回転と復元、CSS 色・TSX 見出しの更新、日本語と診断、復旧、タップ、ソフトウェアキーボードでの英数字入力と消去、画面遷移と左端からのスワイプ、支援技術からの閉じる操作、背面からの復帰、2 本指タップ、`UITextInput` による日本語の未確定文字・選択と確定 | 実機、日本語キーボードでの候補選択、選択メニュー、全機種のセーフエリア |
| Android | Pixel 10 Pro 相当の AVD、API 37、arm64-v8a、16 KB ページ、Java・JNI・QuickJS | APK の生成と起動、開発接続、CSS・TSX の差分と描画面への提出、JVM での描画・入力・画像のテスト、AVD でタップ、回転、英数字入力、システムの戻る操作、背面での更新と復帰、2 本指の移動・解放・中断、`InputConnection` による日本語変換と絵文字の削除 | 実機、日本語キーボードでの候補選択、x86_64。API 26〜36 の実行も未検証 |
| Web | ブラウザの JS、Rust の WebAssembly、Canvas | カウンター、ボタンとキーボード、縦横と狭い画面、入力、状態保持の有効・無効、診断と復帰、静的ビルド | Safari・Firefox・Edge の網羅試験、スマートフォン上のソフトキーボード、IME の候補位置 |
| headless | QuickJS、CPU 描画と PNG | CLI の操作と表示検査、スナップショット、訂正前後の更新、JS エンジン間のカウンター比較 | OS の入力メソッド、実際のウインドウ、端末上の支援技術は含まない |
| Linux | Wayland と X11、winit、QuickJS、CPU 描画、AT-SPI | x86_64 のビルド、開発版と同梱版の起動、仮想の X11 画面でカウンター、日本語、大きさの変更、更新、型エラーからの復旧、終了。仮想の Wayland では同梱版の起動 | 実際のデスクトップ、arm64、日本語入力、支援技術、複数の倍率。[実装の範囲と制限](../crates/ruvo-shell-linux/README.md) |
| Windows | Win32、QuickJS、CPU 描画、GDI、IMM32、UI Automation | mingw で作った開発用のホストを Wine で起動し、描画、スクロール、OS の操作部品とダイアログの操作 | Windows 上のビルド (MSVC)、起動、すべての操作。[実装の範囲と制限](../crates/ruvo-shell-windows/README.md) |

## 署名と配布

| 対象 | 使える操作 | 署名 | 未確認 |
|---|---|---|---|
| Android | `ruvo build android` (APK)、`--release` (AAB) | 手元用はテスト鍵、`--release` は自分の鍵か自動で作る鍵、`--submit` で Google Play へ | 本物の鍵での AAB、実機、ストア提出 |
| iOS | `ruvo build ios` (シミュレーター用)、`--release` (IPA、macOS で実行) | 手元用はアドホック、`--release` は Xcode の自動署名か指定の証明書、`--submit` で App Store Connect へ | 自動署名、IPA の作成と提出、実機 |
| macOS | `ruvo build macos` | アドホックか Developer ID。公証はしない | 本物の証明書、公証、ほかの Mac での起動 |
| Windows | `ruvo build windows` | 指定があれば `signtool`、なければ署名なし。インストーラーは作らない | ビルドと署名の実行 |
| Linux | `ruvo build linux` (フォルダー) | なし | 配布先のディストリビューションでの起動、パッケージ形式 |

コマンドと必要な値は [リリースの手順](use/release.md) と [アプリの ID と署名](use/app-signing.md) にあります。つないだ実機へ直接入れる場合は `ruvo build ios --install` か `ruvo build android --install` を使います（[手順](use/device-install.md)、実機では未確認）。

## 同一ソースと更新

`ruvo dev macos ios android web` は 1 回の更新を全対象に届けます。カウンターで CSS の色、TSX の見出しと加算量の変更、型エラー、修正の順に実行しました。状態値は端末間で独立です。フォント、画素密度、ソフトキーボード、安全領域の違いがあります。JS の適用通知と描画通知の解釈は [開発時の流れ](dev-update-flow.md) を参照してください。

## 設定と端末情報

macOS、iOS、Android のアプリ専用領域と Web の `localStorage` で、非機密の文字列の保存、読み込みと削除を確認しました。画面なしの検査ではテスト用の領域を明示的に作成します。[端末情報と保存先の制限](api/storage.md) を参照してください。

## コピーと触覚

[端末操作](api/device.md) の文字列コピーは macOS、iOS、Android と対応するブラウザに実装しました。触覚は対応する iOS・Android 端末に限定します。iOS シミュレーターは非対応です。テストでは代替の書き込み先に届く文字列と触覚の要求、拒否と中止を検証しました。実機での振動とシステムのクリップボードの書き換えは未検証です。

## 通信、機密情報、生体認証、共有

[WebSocket](use/websocket.md) は Web、iOS、Android、macOS、Windows、Linux に実装しました。実機や画面での動作は未確認です。

[通信](use/network.md)は Web、iOS、Android、macOS、Windows、Linux、[機密情報の保存](use/secure-storage.md)と[生体認証](use/biometrics.md)は iOS、Android、macOS、[共有](use/share.md)は iOS、Android、macOS と対応するブラウザに実装しました。Android エミュレーターでは保存、読み出し、削除に成功しました。iOS シミュレーターでも保存、再起動後の読み出し、削除に成功しました (2026-12-26)。macOS はキーチェーンへの書き込みを試していません。Web、ヘッドレス、Linux は `isAvailable()` が `false` で、通常の保存先への代わりの保存はしません。そのほかの実機や画面での動作は未確認です。

## 位置情報

[Location.current](api/location.md) は Web と、Android API 30 以降・iOS・macOS の専用同梱版で、操作に応じて一度だけおおよその位置を取得します。iOS と macOS の許可画面と測位は、まだ確認していません。Android の開発版では代役を使ってください。ブラウザの許可設定や端末の位置には触れず、架空の座標を使って確認しました。

## 端末の機能

[写真](use/photos.md)、[端末の状態](use/system.md)、[バックグラウンド更新](use/background-tasks.md)、[連絡先](use/contacts.md)、[カレンダー](use/calendar.md)、[イベントとセンサー](use/events.md)は、各ページに書いた OS に実装しました。どの OS でも、実機での動作は未確認です。

[CSS](css-compatibility.md) の奥行きのある変形、背景画像の重ね合わせ、文字の飾り線、角ごとの影は、自動テストで描いた画素だけを調べました。実機とブラウザの画面では未確認です。

## 写真のプレビュー

[Camera.capture](api/camera.md) は Android と iOS の撮影画面、Web の画像選択に対応します。iOS のシミュレーターでは OS の写真選択で代用する想定ですが、iOS 27.2 ではカメラの許可の確認が出て、画面の検査が失敗します。macOS は同梱版でシートに映像を表示して撮影します（未確認）。ヘッドレスでは `isAvailable()` が `false` を返します。検査では Android エミュレーターで撮影先に代役を使い、Web では選択するファイルを合成画像に置き換えました。実際のカメラと写真ライブラリでの動作は未確認です。

## ウィジェット

[ホーム画面のウィジェット](use/widgets.md) は Android、iOS、macOS の同梱版に実装しました。`registerWidget()` に渡す部品から `<WidgetElement>` を並べて返し、個数の上限はありません。ビルドは確認し、表示は未検証です。Windows は、ウィジェットに必要なパッケージ化の後に検討します（[設計判断](decisions/widgets.md)）。

## 通知の許可と投稿

[ローカル通知](api/notifications.md) は iOS、アプリ識別子付きの macOS 同梱版、Android と対応する Web ブラウザが対象です。確認画面を開かない状態照会と、押下時の許可申請、即時投稿に分けています。ブラウザは安全な接続と API の対応が必要で、ヘッドレスでは代役を使えます。通知の許可は利用者が変更できるため、アプリで対応状況と現在の許可を別々に確認します。

## 入力とアクセシビリティ

Rust が意味情報を作り、ホストが OS やブラウザにラベル、役割、状態、操作を公開します。Mac の支援技術用ボタン操作、Web での入力欄への直接入力、選択範囲の置換とキーボード操作に加え、[仮想端末](mobile-testing.md) の画面で個別の文字、ボタン、選択状態と入力欄を識別し、表示された位置での操作を確認しました。VoiceOver と TalkBack の音声、読み上げ順、端末上での全操作は未検証です。複数行の入力欄と元に戻す操作は共通エンジンだけが対応し、各ホストのキーと入力メソッドへの接続は未対応です。画像はホストごとに利用できるデコーダーが異なり、型宣言だけで全形式の表示は保証されません。

## ビルド出力

| コマンド | 出力先 | 用途 |
|---|---|---|
| `ruvo build macos` | `dist/macos/Ruvo.app` | この Mac でのテスト用。アドホック署名 |
| `ruvo build ios` | `dist/ios/Ruvo.app` | シミュレーター用。`--release` で提出用の IPA を作る（[リリースの手順](use/release.md)） |
| `ruvo build android` | `dist/android/Ruvo.apk` | 1 ABI のローカル署名 APK。`--release` で提出用の AAB を作る（[リリースの手順](use/release.md)） |
| `ruvo build web` | `dist/web/` | HTTP で提供する静的ファイル一式。WASM の MIME 型は `application/wasm` |

開発版の接続は手元のアプリの確認に限ります。提出用のファイルの作成は実際の鍵と実機で試していません。公証と端末への直接の配布は含みません。[安全上の制約](security.md) を読んでから配布の判断をしてください。
