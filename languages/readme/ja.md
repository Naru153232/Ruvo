# Ruvo

[English](../../README.md) · **日本語** · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

TypeScript、TSX、CSS で書いた同じ画面を、macOS、iOS シミュレーター、Android エミュレーター、Web で動かすためのフレームワークです。0.1 系は初期開発版です。

表示の順序、レイアウト、描画命令と当たり判定は Rust が計算します。ネイティブのウィンドウには各 OS の API を使います。アプリの実行に npm パッケージは不要です。

## npm から始める

Node.js 22.18 以上と [rustup](https://rustup.rs) を入れてから、次を実行します。

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo dev web
```

`ruvo init` は `package.json` に CLI と同じ版の SDK（`ruvo`）を書き、そのままインストールまで済ませます。失敗した場合は、次の `ruvo dev`、`build`、`check` などでもう一度試します。インストール後はオフラインでも使えます。新しい版が公開されていれば、実行時に[自動で更新](../../docs/cli.md#自動更新とオフライン)します。Ruvo のソースは CLI と一緒に入り、見つからなければ同じ版を自動で取得します。

## クローンして始める

Node.js 22.18 以上（npm を含む）と [rustup](https://rustup.rs) を入れてから、次を実行します。

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

これで `ruvo` コマンドが使えるようになります。アプリを作りたい場所で実行してください。

```sh
ruvo init my-app
cd my-app
ruvo dev web
```

Rust がない場合、`node scripts/install.ts` は許可を確認してから導入します。そのほかの足りない道具は `ruvo doctor` が調べて導入を案内します（[ツールの導入](../../docs/use/tool-install.md)）。

`ruvo init my-app` は `my-app` フォルダーを作り、Hello Ruvo を表示するアプリを置きます。名前を省くと今いるフォルダーに作ります。`src`、`tsconfig.json`、`package.json` が既にある場合は止まります。CLI はクローンしたソースを使うので、`Ruvo` フォルダーは消さないでください。更新は `git pull` の後に `node scripts/install.ts` をもう一度実行します。

依存は、npm から始めた場合と同じく `ruvo init` でインストールされます。

## カウンターを動かす

Mac でこのリポジトリを開き、[rustup](https://rustup.rs)（Rust の版は `rust-toolchain.toml` で固定しています）、Node.js と npm、Xcode のコマンドラインツールが使えることを確認します。開発時の動作確認には Node.js 24 を使っています。

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

「＋」「−」「リセット」を押してみてください。次に `examples/counter/src/App.css` の青色を変え、`App.tsx` の見出しを書き換えます。保存すると、互換性のある状態を引き継いで再描画します。終了はウィンドウを閉じるか、ターミナルで Ctrl+C です。

初回はホストのビルドに時間がかかります。次回からはキャッシュを使います。クローンから入れた CLI は、ホストの準備にこのリポジトリを使います。リポジトリを移した場合は `RUVO_SOURCE` を新しいルートに設定してください。

## 同じコードを別の環境で試す

```sh
rustup target add wasm32-unknown-unknown
ruvo dev macos web
```

Web はブラウザの Canvas と WebAssembly を使います。モバイルは [準備手順](../../docs/getting-started/README.md) に従って SDK と仮想端末を用意してください。

```sh
ruvo devices
ruvo dev ios
ruvo dev android
ruvo dev macos ios android web
```

仮想端末は名前を指定して起動できます。複数ターゲットを選んでも起動する開発サーバーは 1 つです。Linux と Windows を含む対象ごとの確認範囲、署名と配布の制限は [環境別の対応状況](../../docs/platform-support.md) を参照してください。

## 動作確認とビルド

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web
ruvo build macos --optimize size
```

`test` は QuickJS と Rust の描画処理を使い、表示名でボタンを探します。`build` は開発サーバーに依存しない成果物を `dist/<対象>` に作ります。Apple 向けの .app と Android の APK はローカル確認用です。配布の制限は [環境別の対応状況](../../docs/platform-support.md) にまとめています。

## 動きの違いを試す

Ruvo リポジトリのルートに戻って、次のサンプルを開きます。

```sh
ruvo dev macos --root examples/motion
```

「再生」を押すと、青い棒は指定した時間で目標に到達し、オレンジの棒は目標を行き過ぎてから戻ります。OS で視差効果を減らす設定を使っている場合は、両方ともすぐに終点を表示します。

## 指で星を動かす

```sh
ruvo dev ios android --root examples/touch
```

[星を結ぶ](../../examples/touch/src/App.tsx) では、同時に触れた位置に星が現れ、触れた順に線でつながります。指を一本だけ離すと残りの星がつながります。Mac や Web ではマウスのドラッグで星を動かせます。

## 画面を行き来する

```sh
ruvo dev web --root examples/navigation
```

「読書ノート」で本を選び、メモを書いて一覧に戻れます。[ファイル保存](../../docs/api/files.md) に対応する環境では、再起動後も「メモ」タブから読み返せます。[画面遷移のガイド](../../docs/api/router.md) に、`ruvo/router` で画面を登録して引数を受け取る例があります。

## 配色を保存する

```sh
ruvo dev macos --root examples/preferences
```

「ダーク」を選び、保存完了後にアプリを終了して同じコマンドで開き直します。「初期設定に戻す」を押すと端末の配色に戻ります。[設定の保存と端末情報](../../docs/api/storage.md) に Web での保存範囲と制限もまとめています。

## 色コードをコピーする

```sh
ruvo dev macos --root examples/device
```

「和の色見本」で「数値を見る」を押すと、[遅延読み込み](../../docs/compiler.md) で RGB と HSL を計算します。色を選び、「色コードをコピー」を押すとクリップボードに書き込みます。対応するモバイル端末では色の変更に触覚を添えます。[コピーと触覚のガイド](../../docs/api/device.md) に操作の条件と失敗時の処理があります。

## 通知を試す

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

[お茶の時間](../../examples/notifications/src/App.tsx) は起動時に通知の設定を読みます。「通知の許可を求める」と「通知を送る」は別々の操作です。[通知のガイド](../../docs/api/notifications.md) では、実際の通知を出さずに試す方法も紹介しています。

## 一枚の写真を表示する

```sh
ruvo dev android web --root examples/camera
```

[旅の一枚](../../examples/camera/src/App.tsx) は押下後に Android か iOS の撮影画面、macOS の同梱版ではカメラの映像のシート、または Web の画像選択を開きます。iOS は現在シミュレーター版だけを作れるため、写真選択になります。写真は長辺 640 画素までのプレビューとして画面に置きます。[撮影のガイド](../../docs/api/camera.md) で実際のカメラや写真を使わない試し方も説明します。

## おおよその位置を確認する

```sh
ruvo dev web --root examples/location
```

[いまの座標](../../examples/location/src/App.tsx) はボタンを押した時に一度だけ位置を求めます。[位置情報のガイド](../../docs/api/location.md) に、実際の位置を使わずに拒否や時間切れを試す手順があります。

## 目的から探す

| 目的 | 読むもの |
|---|---|
| まず試す | [導入](../../docs/getting-started/README.md) ・ [カウンターの作り方](../../docs/tutorials/counter.md) ・ [サンプル](../../docs/examples/README.md) |
| アプリを書く | [書き方の早見表（AI にも）](../../docs/ai-guide.md) ・ [SDK とイベント](../../docs/api/README.md) ・ [CSS 対応表](../../docs/css-compatibility.md) ・ [ファイル保存](../../docs/api/files.md) ・ [設定](../../docs/api/configuration.md) |
| コマンドを調べる | [CLI](../../docs/cli.md) ・ [セットアップとキャッシュ](../../docs/setup-and-cache.md) ・ [更新と復旧](../../docs/dev-update-flow.md) |
| 実装を理解する | [アーキテクチャ](../../docs/architecture.md) ・ [設計判断](../../docs/decisions/README.md) ・ [依存関係](../../DEPENDENCIES.md) |
| 動作と性能を検証する | [検証結果](../../docs/verification.md) ・ [検証手順](../../docs/contributing.md) ・ [リリース前の確認](../../docs/release-check.md) ・ [性能の考え方](../../docs/performance.md) ・ [実測](../../docs/benchmarks.md) ・ [安全上の制約](../../docs/security.md) |
| 開発状況を追う | [ロードマップ](../../docs/roadmap.md) ・ [変更履歴](../../docs/changelog.md) ・ [初期仕様](../../docs/initial-specification.md) |
