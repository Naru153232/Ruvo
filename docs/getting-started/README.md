# はじめての Ruvo

## 1. 開発ツールを準備する

CLI だけを使う場合は、Node.js 22.18 以上と [rustup](https://rustup.rs) を入れて `npm install -g @ruvodev/cli` を実行し、「2. 対象を準備する」へ進みます。

クローンから入れる場合は、リポジトリのルートで以下を実行します。Rust は [rustup](https://rustup.rs) で導入します。このリポジトリは [`rust-toolchain.toml`](../../rust-toolchain.toml) で版と対象ターゲットを固定しているため、最初の `cargo` の実行時に自動で取得します。Node.js 24 と npm は型検査と SDK 開発に使います。

まとめて入れる場合は `node scripts/install.ts` を実行します。下の `npm ci` と `cargo install` を順に実行します。

```sh
rustc --version
cargo --version
node --version
npm --version
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo version
```

`ruvo` が見つからないときは `$HOME/.cargo/bin` が PATH に入っているか確認します。インストールせずに使う場合は `cargo build --locked --release -p ruvo-cli` でビルドし、以下の `ruvo` をその実行ファイルの絶対パスに置き換えてください。

## 2. 対象を準備する

一つの環境から始められます。`doctor` は必要なツールの検出結果と足りない項目を表示します。`setup` は事前にコンパイルしておきたいときだけ使います。

### macOS

Xcode のコマンドラインツールと macOS SDK が必要です。`ruvo doctor macos` で確認します。開発用 .app の作成にはローカルの `codesign` が使われます。

### Web

```sh
rustup target add wasm32-unknown-unknown
ruvo doctor web
```

既定のブラウザが開きます。開く先を自分で選ぶときは `ruvo dev web --no-open` を使い、表示されたローカル URL に接続してください。`--port 8080` でポートを固定できます。

### Linux

C コンパイラーと、Wayland か X11 のデスクトップが必要です。`ruvo doctor linux` で確認し、`ruvo dev linux` で起動します。引数なしの `ruvo dev` は Web を開きます。このホストはまだビルドと動作の確認をしていません。[対応の範囲](../../crates/ruvo-shell-linux/README.md) を参照してください。

### iOS シミュレーター

Mac に Xcode と iOS シミュレーターのランタイムを用意します。次は Apple Silicon の例です。Intel Mac の Rust ターゲットは `x86_64-apple-ios` です。

```sh
rustup target add aarch64-apple-ios-sim
ruvo doctor ios
ruvo devices ios
```

端末がなければ Xcode でシミュレーターを作ります。起動先は `ruvo dev ios --device "端末名"` で指定できます。名前が重複するときは一覧の UDID を使います。

### Android エミュレーター

Android Studio の SDK Manager で SDK Platform 35 以上、Build-Tools 35 以上、Platform-Tools、Emulator、NDK を用意します。Device Manager で API 26 以上の仮想端末を作成します。JDK 17、NDK 28.2、ARM64 の環境で検証しました。

```sh
rustup target add aarch64-linux-android
ruvo doctor android
ruvo devices android
```

x86_64 の AVD は `x86_64-linux-android` を使います。SDK の場所を変更した場合は `ANDROID_HOME` を、JDK の場所を変更した場合は `JAVA_HOME` を確認します。`ruvo dev android --device AVD名` で対象を選びます。起動済みのエミュレーターも利用できます。

## 3. アプリを作る

```sh
ruvo init hello-demo
cd hello-demo
ruvo check
ruvo dev macos
```

`ruvo init` は依存をインストールしません。上の `ruvo check` のような最初の実行で自動的に入ります（`npm install` を先に実行しても構いません）。エディターの型補完は、インストールの後に使えます。

既存のフォルダでは `ruvo init` を使えます。`src`、`tsconfig.json`、`package.json` が存在する場合は止まります。既存の `.gitignore` は維持するため、必要に応じて `node_modules/`、`dist/`、`*.ruvo-lock` を追加してください。

開発中は `src/App.tsx` と `src/App.css` を編集します。型検査はプロジェクトの TypeScript、リポジトリの SDK の TypeScript、PATH にある tsc の順に探します。整形にはモジュール版の TypeScript が必要です。

## 4. 最初の確認

```sh
ruvo test --size 390x844 --expect "Hello Ruvo" --snapshot first.png
ruvo build web --optimize size
python3 -m http.server 8080 --bind 127.0.0.1 --directory dist/web
```

Python 3 を使う最後の例では [ローカルの Web アプリ](http://127.0.0.1:8080/) を開きます。HTTP サーバーは Ctrl+C で終了します。`file://` から開くと JavaScript モジュールや WASM の読み込みに失敗する場合があります。

## よくあるつまずき

| 表示・症状 | 対処 |
|---|---|
| キャッシュがありません | `ruvo setup 対象名` を実行するか `--frozen` を外す |
| 依存のインストールに失敗する、TypeScript が見つからない | Node.js とネットワークを確認し、作成したアプリで `npm install` を実行する |
| 設定を変えたのに動作が同じ | `ruvo.config.ts` は起動時に読み込むので `dev` を再起動する |
| 型や CSS のエラー | ファイル名、行と列を確認し修正して保存する。成功時に診断表示が消える |
| 出力先に変更済みファイルがある | 必要な内容を残し、別の `--out-dir` を選ぶ |
| ブラウザが切断された | 開発コマンドが生きているか確認する。再起動後は新しい URL を使う |

次は [カウンターの操作を変える](../tutorials/counter.md) に進みます。
