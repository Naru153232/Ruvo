# Ruvo CLI 0.1.0

`ruvo help` でコマンド一覧、`ruvo help dev` などで個別の引数を確認できます。アプリを対象とするコマンドの既定は現在のディレクトリです。最初に実行するファイルは `ruvo.config.ts` の `entry`、なければ `src/App.tsx` です（[起動画面と最初に実行するファイル](use/splash.md)）。リポジトリから試す場合は `--root examples/counter` を追加します。

## 作成・準備

| 実行例 | 内容 |
|---|---|
| `bun create ruvo my-app` / `npm create ruvo my-app` | [`create-ruvo`](use/create-ruvo.md) が `ruvo init my-app` を呼ぶ（`create-ruvo` の公開前は使えない） |
| `ruvo init my-app` | フォルダーを作り、Hello Ruvo のアプリ(TSX、CSS、SDK 型、厳格な tsconfig、package.json)を置く。名前を省くと今いるフォルダーで初期化する。既存のソースやプロジェクト設定との衝突時は中止する |
| `ruvo upgrade` | CLI 本体を最新の版にする。npm、bun、pnpm、yarn のうち入れた方法で更新し、クローンでは `git pull --ff-only` の後に実行中の CLI のコミットと SDK の版を照合する。最新版なら一行だけ表示して終了する。更新したときだけ PATH にある別の `ruvo` をまとめる |
| `ruvo update` | CLI 本体に新しい版があれば先に更新し（クローンから入れた場合は `git pull` と `cargo install`。Windows は `ruvo upgrade` の手順）、アプリの npm の依存を package.json の版の範囲内で更新し、`ruvo`（以前のプロジェクトでは `types/ruvo`）をこの CLI の版にして以後も CLI の版に合わせる。版が変わったパッケージだけを `名前 旧 → 新` で表示し、なければ 1 行で知らせる。版を固定した依存とアプリの実装は変更しない。クローンから入れた CLI は、依存を `<=版` で指定して npm にある版を解決し、`node_modules/ruvo` には手元の SDK を置く（手元にもなければ SDK は黙って変えない） |
| 更新の速さ | `ruvo update` は直接の依存の最新版だけを先に並行して調べ、すべて最新ならパッケージ管理の更新は動かさない（独自の取得先の設定がある場合は常に動かす） |
| 開発版の優先 | クローンから入れた開発版があれば、npm などで入れた版より常に優先する（`ruvo update` も開発版で実行する） |
| `ruvo version` | 実行中のバージョンを表示する。クローンから入れた場合は `0.1.0 (dev.3 1a2b3c4)` のように、入れるたびに増える開発版の番号とコミットを付ける（npm 版は版だけ） |
| 開発版の表示 | クローンから入れた開発版は、`dev`・`build`・`check`・`lint`・`test`・`setup`・`inspect`・`benchmark` の前に `ruvo 0.1.26 (dev.3 1a2b3c4) を使用しています` のように標準エラーへ一度表示する（npm 版と `--json` では出さない） |
| `ruvo doctor web --json` | ツール、SDK、Rust ターゲット等の検査結果を表示する |
| `ruvo devices ios --json` | 端末名と識別子を列挙する。android では AVD 名、引数なしでは両方を調べる |
| `ruvo setup macos web` | 開発ホストをコンパイルしてキャッシュする |
| `ruvo cache web --verify --json` | キャッシュ内のホスト一覧とサイズを出す。`--verify` でハッシュも照合する |
| `ruvo cache --usage --json` | ホストと Cargo の中間生成物ごとにファイル数とバイト数を出す |
| `ruvo cache --prune --limit-mib 1024` | [整理候補](setup-and-cache.md)を表示する。実際に削除する場合だけ `--apply` を付ける |

CLI のソース参照先は `--source`、`RUVO_SOURCE`、CLI をコンパイルした場所の順です。npm 版は起動役が `@ruvodev/source` を指定し、指定がなければ同じ版を取得します。保存先は `RUVO_HOME` で変更できます。`setup` はプロジェクトを指定せずに実行できます。

## 設定の移行

`ruvo check` は移せる設定を案内します。`ruvo check --fix`、通常の `ruvo dev` と
`ruvo update` では [ruvo.config.ts](api/configuration.md) の指定を各 OS の欄に移します。
登録済みの公開設定を維持し、未登録の環境変数を公開することはありません。

## 起動

```sh
ruvo dev
ruvo dev macos web --frozen
ruvo dev web --port 8080 --browser safari
ruvo dev web --no-open
ruvo dev ios --device "iPhone 18 Pro"
ruvo dev android --device Pixel_10_Pro
ruvo dev ios --device
ruvo dev headless
```

起動先を省略した `ruvo dev` は、そのプロジェクトで前回使った起動先を使います。記録がなければ、Mac では macOS、ほかでは Web を起動し、設定の `platforms` に含まれない場合はその先頭を使います。`--device` で選んだ iOS と Android の端末も覚え、次の起動でその端末があれば使います。`emulator-5554` のような ID は起動順で変わるので覚えません。記録は `RUVO_HOME` の `last/` に置き、プロジェクトには書きません。

`--device` は `-d`、`--simulator`、`--udid` とも書けます。値を付けずに指定すると、仮想端末の一覧が出て、矢印キーで選べます（`*` は起動中の iOS シミュレーター）。この場合は起動先に `ios` か `android` のどちらか 1 つを指定してください。iOS の名前は大文字と小文字を区別せずに探します。起動した端末の画面は、Xcode の Device Hub か Simulator に表示します。

端末名は例です。手元で `ruvo devices` の結果を確認してください。`--device` は起動対象に共通の値なので、異なるモバイル端末名を同時に指定することはできません。

iOS と macOS のアプリを作って動かすには、Xcode を入れた Mac が必要です。Windows と Linux で `ruvo dev ios` や `ruvo build ios` を実行すると、準備を始める前にその旨を表示して終わります。

### 実行中のキー操作

`ruvo dev` を端末で実行している間は、次のキーを押すと操作できます（Enter は不要）。起動先が複数あるときは、すべてに効きます。

| キー | 操作 |
|---|---|
| `r` | 画面を最初の状態から読み込み直す |
| `R` | コンパイルからやり直し、アプリを終了して起動し直す。ブラウザは読み込み直しだけ。変換に失敗した場合は、動いているアプリを残す |
| `c` | 変換の保存分を捨てて全部を再コンパイルし、`.env` を読み直す。アプリのネイティブコードが変わっていれば起動し直す |
| `h` `?` | キーの一覧を表示する |
| `q` | 終了する（Ctrl+C と同じ） |

`ruvo.config.ts` の変更は、`ruvo dev` を起動し直すと反映します。入力が端末でない場合（CI など）と、`&` で裏に回した場合は、キーを読みません。

| 引数 | 意味 |
|---|---|
| `--entry src/Main.tsx` | ルートからの相対パスで起点を変える（設定の `entry` より優先）。check、lint、test、inspect、benchmark、build も対応 |
| `--frozen` | キャッシュがなければ準備せず終了する。test でも使用可能 |
| `--no-open` | ブラウザやシミュレーターの GUI を自動で開かない |
| `--browser` | chrome、safari、firefox、edge から指定する。対象ブラウザの導入が必要 |
| `--port` | Web の HTTP ポート。省略すると未使用のポートを選ぶ |

`dev` は最初に接続する端末へ全件を送り、保存後は変更分を共有します。複数の画面は独立した状態を持ちます。アプリの `console` と例外は[端末の名前を付けて表示](dev-update-flow.md#ログと例外)します。Ctrl+C で開発サーバーを止めます。ブラウザと仮想端末本体は自動終了しません。

## JSON 出力

`check`、`lint`、`test`、`build` に `--json` を付けると、標準出力に 1 つの JSON を書きます。途中経過、警告、ホストの出力、型エラーの原文は標準エラーに出ます。終了コードは指定しない場合と同じです。CSS とコンポーネントの警告は `diagnostics` に含みません。引数の誤りは JSON にせず、終了コード 2 になります。

```json
{"ok":false,"command":"check","error":"…","diagnostics":[{"file":"src/App.tsx","line":12,"column":5,"code":"RUVO-TS-2322","message":"TS2322 …"}]}
```

ソースに原因がない失敗では `diagnostics` が空になり、`error` に理由が入ります。成功時は `ok` が true で、`build` は `platform`、`path`、`bytes`、`test` は `presses`、`expects`、`snapshot` を加えます。

## 開発環境の診断

`ruvo doctor` は macOS、iOS、Android、Web をまとめて調べ、足りない項目には必要な理由と対処を表示します。macOS 以外では Apple の対象を「この OS では使えません」と示します。引数なしの場合、終了コードが 1 になるのは、共通の項目か標準の起動先（Mac は macOS、ほかは Web）が足りないときだけです。`ruvo doctor android` のように対象を指定すると、その対象の不足で 1 になります。ブラウザは任意の項目で、終了コードには影響しません。

足りない道具は、許可を確認してから導入できます。次のコマンドは、道具の置き場所を許可を得て PATH に追加します。

```sh
ruvo path
```

方法は [ツールの導入](use/tool-install.md) を参照してください。

`ruvo init` は作成後に同じ診断を行い、足りない項目を表示します。不足があっても作成は成功します。

## 検査・整形

```sh
ruvo check
ruvo lint
ruvo format --check
ruvo format
ruvo test --size 390x844 --press ＋ --press − --expect 0
ruvo inspect --json
ruvo benchmark --iterations 100 --json
```

- `check` は OXC、CSS、依存解決、公式 TypeScript による型検査を行います。Engine が読めない CSS は `警告 src/App.css:3 …` の形で表示し、検査は成功します。`lint` は未使用の宣言、引数、戻り値の漏れや switch のフォールスルーも検査します。
- `format` は公式 TypeScript の言語サービスで `src` 内の TS、TSX、JS、JSX とルートの `ruvo.config.ts` を整形します。CSS、生成済みの型、宣言ファイル、隠しディレクトリ、シンボリックリンクは対象外です。`--check` は書き込まず、差分があれば失敗します。
- `test` は型検査後に headless ホストで実際のアプリを動かします。`--press` を記述順に行った後、`--expect` をすべて検査します。名前が同じ複数のボタン、無効なボタン、存在しないラベルは失敗です。`--drag x1,y1,x2,y2` は `--press` の後にマウスで動かし、`--expect-selected 文字` は選ばれた文字と比べます。`--snapshot 画面.png` は成功した場合に新規保存します。
- `inspect` は依存、各ファイルの圧縮前のバイト数、配布時の JS 合計を表示します。`--json` の `nativeFeatures` は、同梱する SDK が必要とする `storage`、`files`、`haptics`、`notifications`、`camera`、[明示設定を反映した `location`](api/location.md)、`network`、`secrets`、`biometrics`、`share`、[設定を反映した `widgets`](use/widgets.md) を示します。[対象 OS が実装する機能](decisions/features.md) だけをビルドします。ネイティブホストの容量は別です。
- `inspect --json` の `ui` は [固定の JSX](compiler.md) をファイルごとに数えます。`staticElements` の内数が `staticLeaves` です。`dynamicElements` との合計が JSX 要素の記述数です。
- `inspect --json` の `lazyModules` は、[遅延評価](compiler.md) の経路からだけ参照するモジュール ID の一覧です。該当しなければ `[]`、解析できなければ `null` を返します。起動処理から直接 `import()` を呼んだ場合も一覧に含むため、実際の評価時刻は呼び出し方によります。
- `benchmark` は初回 5 回を除外し、全変換と内容が同じエントリの再変換を 1〜10000 回測定します。保存から表示までの値は [別の計測](benchmarks.md) を参照してください。

## 開発サーバーなしで動くビルド

つないだ実機に直接入れる場合は `ruvo build ios --install` か `ruvo build android --install` を使います ([手順](use/device-install.md))。

```sh
ruvo build macos --format app
ruvo build ios --optimize size
ruvo build android --format apk
ruvo build web --format html --out-dir dist/preview
ruvo build linux --format folder
ruvo clean --dry-run
ruvo clean macos
```

`--optimize` は debug、balanced、size、speed を選べます。仕様 21.5 のプロファイルとは、development が `ruvo dev` の開発用ホスト、debug が `debug`、release が `balanced`、release-size が `size`、release-speed が `speed` に対応します。

balanced(標準、おすすめ)は容量寄りの最適化と fat LTO で、大きな一覧の速さを保てる中で一番小さくなります。size はさらに小さくなりますが、大きな一覧の描画が約 2 倍遅くなります。speed は速さ優先です。debug 以外は `panic = "abort"` で、描画の部品と QuickJS はどの設定でも速さを保ちます。開発用ホストは待ち時間を短くするため最適化を弱めています。コンパイルは全コアを使いますが、ほかのアプリを先に動かせるように優先度を下げます。

配布版には、使っている機能だけを入れます。SVG の処理は `.svg` の素材か `svg` 要素があるとき、Linux の PNG、JPEG、GIF、WebP の展開は素材にその形式があるときだけ含めます。ネイティブの同梱ファイルは素材を Base64 にせず、元の大きさのまま入れます。

debug は開発接続を含まない配布版のまま、Rust の記号と行の情報を残し、オーバーフローなどの検査を有効にします。JS、CSS、画像は縮めません。容量が大きくなるので配布には使わないでください。macOS と iOS の行の情報は、ビルドした端末の `RUVO_HOME` の中間生成物を参照します。

それ以外の設定では、`build.minify` が true なら CSS のコメントと余分な空白を削ります。画像は、PNG の文字情報と更新日時、JPEG のコメントと編集ソフトの情報を外します。画素は変えず、再圧縮もしません。

Web は HTML、JS、CSS、WASM、リソースを同じ場所から HTTP で配信してください。`--release` を付けない iOS の .app はシミュレーター用です。Linux は実行ファイル `Ruvo` と `resources` を 1 つのフォルダに出力します。2 つは同じ場所に置いてください。APK は選択された 1 種類の ABI 用です。ストアに提出する IPA と AAB は `--release` で作ります（[手順](use/release.md)）。ストアへの送信は行いません。

`--symbols <フォルダー>` は、エラーの位置を調べる[対応表と照合用の一覧](use/release.md#不具合の位置を調べる)を配布先の外に作ります。既定の出力先は `dist/<対象>` です。`--out-dir` にはプロジェクト内の相対パスを指定します。`clean` は標準出力先の生成記録を照合して、未変更のディレクトリだけを削除します。別の出力先、エンジンキャッシュ、アプリのソースは削除しません。

コマンドが成功すると終了コード 0、実行時の失敗には 1、コマンドライン引数の形式エラーには 2 を返します。`dev` は編集時のエラーを表示し、修正と再保存を待ちます。

## コンポーネントの警告

`ruvo check` と `ruvo lint` は、アプリから読み込む JSX / TSX 内で使っている部品について、ファイル名、行、列、コード、代替案を標準エラーに表示します。警告だけで検査が失敗することはありません。

| コード | 意味と対処 |
|---|---|
| `RUVO-UI-001` | 非推奨の部品。`NativeBottomTabs` は `ruvo/bottom-tabs` の `BottomTabs` に移行し、`appearance="glass"` を指定します。`NativeBottomTab.View` は `BottomTab.View` に `options={{ appearance: "glass" }}` を指定し、子を `BottomTab.Item` に変えます。`Tabs` は `Tab.View` と `Tab.Item`、`GlassPanel` は `GlassView` と `Text` に移行します。 |
| `RUVO-UI-002` | 設定の `platforms` に指定したすべての対象で表示できない部品。`SymbolView` は iOS と macOS、`AppleSignInButton` は iOS、`WebView` と `PdfView` は iOS、macOS、Android、Web で表示できます。ほかの環境には `fallback` を用意します。 |
| `RUVO-UI-003` | `ruvo` から直接読み込めない名前。たとえば `WebView` は `ruvo/web-view` から読み込み、`TextInput` には `Input` を検討してください。該当する型エラーがあり候補が分かる場合に表示します。型エラーの終了コードと診断は維持します。 |

たとえば、Web 専用のアプリで [SymbolView](use/symbol-view.md) を使う場合は、同じ意味の文字や画像を用意できます。

```tsx
import { SymbolView, Text } from "ruvo";

// シンボルを表示できない環境には文字を表示する。
export default function App() {
	return <SymbolView name="house" fallback={<Text>ホーム</Text>} />;
}
```

名前付き import の別名と名前空間 import を区別します。型だけの参照、コメント、同名のローカル部品は対象外です。OS の警告は `platforms` の指定がない場合、対応する OS が含まれる場合、`fallback` や属性の展開がある場合、`if`、三項演算子、短絡評価による条件分岐の内側では表示しません。独自のラッパーや実行時に決まる表示までは追跡しません。

## CSS の警告

Engine が読めない CSS があると、`check`、`lint`、`build`、`dev` などはファイル名、行番号、コード、該当行、解決方法を標準エラーに表示します。対応している内容は [CSS 対応表](css-compatibility.md) を参照してください。

| コード | 内容 |
|---|---|
| `RUVO-CSS-001` | 対応していないプロパティ。1 文字の打ち間違いなら正しい名前の候補も表示 |
| `RUVO-CSS-002` | 対応していない値や単位 |
| `RUVO-CSS-003` | 対応していないセレクター |
| `RUVO-CSS-004` | 対応していない `@` ルールや条件 |
| `RUVO-CSS-005` | ルールや宣言の形が読めない |

`ruvo dev` の変換エラーには、型のエラーは `RUVO-TS-番号`、CSS の構文は `RUVO-CSS-100`、参照先が見つからない場合は `RUVO-BUILD-001`、そのほかは `RUVO-BUILD-000` を付けます。

## 表示の言語

原文は英語です。端末の言語に合わせて表示し、対応していない言語では英語で出ます。

対応している言語は、英語 `en`、日本語 `ja`、中国語の簡体字 `zh-CN` と繁体字 `zh-TW`、韓国語 `ko`、スペイン語 `es`、フランス語 `fr`、ドイツ語 `de`、ポルトガル語 `pt`、ロシア語 `ru`、イタリア語 `it`、ヒンディー語 `hi`、インドネシア語 `id`、ベトナム語 `vi`、タイ語 `th`、トルコ語 `tr`、アラビア語 `ar` です。アラビア語は、右から左の表示に対応していないターミナルでは崩れることがあります。
初回の対話できる実行では、端末の言語に合わせるかを尋ねます。「いいえ」を選ぶと一覧から選べます。

```sh
ruvo language        # 上下の矢印キーで選ぶ
ruvo language ja     # auto か言語の名前を直接指定する
```

選択は `~/.ruvo/language`(`RUVO_HOME` があればその下)に保存します。
`RUVO_LANG` を指定すると、保存した選択より優先します。`--yes`、`--json`、対話できない端末では尋ねません。

`ruvo init` が作る画面の文言とコメントも、この表示言語に合わせます。

端末の言語は `LC_ALL`、`LC_MESSAGES`、OS の表示言語(macOS と Windows)、`LANG` の順に調べます。

言語を足すには、`crates/ruvo-cli/locales/ja.tsv` と `crates/ruvo-cli/template/locales/ja.tsv` を写してそれぞれ `<言語>.tsv` を作り、`crates/ruvo-cli/src/language.rs` の `LANGUAGES` に追加します。文言を足したり変えたりしたときは、すべての言語の表を直します。

## 依存の自動インストール

`ruvo init` は `package.json` に依存を書き、最後にインストールします。使う道具は[次の順](#パッケージ管理の道具)で選びます。インストールに失敗しても雛形は残ります。`dev`、`build`、`check`、`lint`、`test`、`format`、`inspect`、`benchmark` は、足りない依存があると先にインストールします。止めるときは `RUVO_NO_INSTALL=1` を指定します。CLI が使える Ruvo のソースがなく、`--source` と `RUVO_SOURCE` の指定もない場合は、同じ版の `@ruvodev/source` を `~/.ruvo/sdk/` に取得します。

### パッケージ管理の道具

npm、bun、yarn、pnpm に対応します。次の順で、最初に決まったものを使います。

1. `--package-manager bun` のような指定、または環境変数 `RUVO_PACKAGE_MANAGER`
2. package.json の `"packageManager"`（例: `"bun@1.2.0"`）
3. ロックファイル（`bun.lock`、`bun.lockb`、`pnpm-lock.yaml`、`yarn.lock`、`package-lock.json` の順）。アプリから親のフォルダーへ順に探します
4. 起動に使った道具（`bunx` など）、または CLI をグローバルに入れた道具
5. 入っている道具（npm、bun、pnpm、yarn の順）

yarn 3 と 4 は、初期設定の Plug'n'Play のまま使えます。Ruvo は `node_modules` を読むので、zip にあるパッケージをアプリの `node_modules` に写します。yarn の設定、`.pnp.cjs`、ロックファイルは変えません。`yarn add` などで依存が変わると、次の `ruvo` のコマンドで写し直します。ワークスペースのパッケージは毎回写し直すので、`ruvo dev` の実行中の編集は起動し直すと反映されます。yarn 4 は公開直後の版を断るため、`npmPreapprovedPackages` を自分で指定していなければ、`ruvo` が実行する yarn では `@ruvodev/*` をその対象から外します。

yarn 2 は、yarn 自体が TypeScript 5 をインストールできません（`YN0066` で失敗します）。`yarn set version stable` で新しい版にしてください。

権限がなくてインストールできないときは、書き込めない場所と直し方を表示します。`sudo` で `npm install` などを実行した後は、ファイルが管理者のものになって起こりがちです。

## 自動更新とオフライン

`dev`、`build`、`check`、`lint`、`test`、`setup`、`update` は、開始前に npm の最新版を調べます（最大 1.5 秒）。新しい版があれば、導入時の npm、bun、pnpm、yarn で CLI を更新し、新しい起動ファイルで元の引数を一度だけ実行します。

- グローバルに入れた CLI はグローバルで更新します。プロジェクト内の `@ruvodev/cli` は、そのアプリで直接宣言した起動ファイルと一致するときに限り、通常依存と開発依存の区別を保って更新します。更新先を特定できないリンクや Plug'n'Play では入れ替えずに案内します。
- アプリの `ruvo`（`npm:@ruvodev/core@…`）または `@ruvodev/core` が古ければ、型検査やコンパイルの前に CLI と同じ版に合わせます。`latest` の指定はそのまま追従します。手動で管理する場合は `package.json` に `"ruvoSdk": "manual"` を指定します。ローカルのリンク、別パッケージ、ワークスペース指定、CLI より新しい版は自動で置き換えません。
- クローンの開発版では、同じ版番号でも変更された SDK のファイルを `node_modules` に反映します。`ruvoDevelopment` の印は開発版のコピーにだけ付け、配布版に戻すときは同じ番号の変更も戻します。ロックファイルに開発機の絶対パスは書きません。
- CLI の変更後は次の `dev` で必要な開発ホストをビルドし直します。`ruvo upgrade` で既に最新なら、再ビルドせず最新であることだけを表示します。

CLI 本体はオフラインのとき、`--json`、`--frozen`、環境変数 `CI`、`RUVO_NO_UPDATE` があるときは、更新せずに進みます。`--help`、`-h`、`--version` で説明や版を表示する場合も更新しません。アプリの依存の準備も止めたい場合は `RUVO_NO_INSTALL=1` を指定します。

クローンからインストールした場合も、`ruvo dev ios` などの起動前に配信元を確認します。対象は `dev`、`build`、`check`、`lint`、`test`、`setup` です。Windows 以外の Cargo のインストール先で、`origin/main` を追跡する `main` に手元の変更や未送信コミットがない場合に限ります。配信元の確認は最大 1.5 秒です。新しいコミットがあれば早送りで取り込み、CLI を入れ直して同じ引数で一度だけ起動します。手動で取り込んだ変更も対象です。更新できなかった場合は手元の本体で続けます。

作業用ブランチ、`--source`、`RUVO_SOURCE`、`RUVO_BIN`、`RUVO_NO_INSTALL` の指定時もクローンの起動時更新を省きます。手動で CLI を更新するには `ruvo upgrade` を実行してください。

`ruvo update` は依存を更新し、必要に応じて設定を移行します。通常依存の別名を CLI が管理するときは `package.json` の `dependencies.ruvo` と `ruvoSdk` を合わせます。最初の依存更新が失敗したときは、更新のために先に変えた指定を元に戻します。途中でほかの変更が入った場合は上書きしません。

クローン版で依存更新後のロックファイルの同期に失敗したときは、手元の SDK を置き直し、更新済みの依存は残してエラーを返します。検査時などの自動準備では、同期できなくても手元の SDK で続行します。更新の失敗時は、表示された診断と `package.json`、ロックファイルの差分を確認してから再実行してください。パッケージ管理の道具による変更は残る場合があります。失敗時のログは末尾の 64 KiB まで表示します。

`ruvo init` は、npm の依存に加えて、ホストのビルドに使う Rust のクレートも取得します。その後はオフラインでも `check`、`dev`、`build` を使えます。Xcode や Android SDK などの道具は、先に入れておく必要があります。

## 版が変わらないとき

`ruvo upgrade` で最新版と分かったら、再ビルド、開発版の番号の更新、ほかの CLI の整理を行いません。先に手動で `git pull` していても、本体が古ければ入れ直します。Windows のクローン版は更新が必要な場合にコマンドを案内します。

別の方法で入れた `ruvo` が PATH に複数あると、`dev`、`build`、`check`、`lint`、`test`、`setup`、`doctor` の実行時と `upgrade` で更新した直後に、自動で1つにまとめます。一番後に入れたもの（同じ時刻なら版が新しいもの）を残し、ほかは入れた道具（cargo、npm、bun、pnpm、yarn）で削除します。`RUVO_NO_UPDATE`、`RUVO_NO_INSTALL`、`RUVO_BIN`、`CI` を指定したときと、`--json`、`--frozen` では何も削除しません。入れ方が分からないものとプロジェクトの依存にあるものは削除せず、`upgrade` のときに場所を知らせます。

ソースから `node scripts/install.ts` で入れたときは、その場でまとめます。`cargo install` を直接使ったときは、続けて `~/.cargo/bin/ruvo consolidate` を実行します（PATH で先にある古い `ruvo` には、この機能がないことがあるため）。`target/release/ruvo` のようにビルドした場所から直接実行するものは、削除の対象にしません。

