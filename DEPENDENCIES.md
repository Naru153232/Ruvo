# 外部依存の選び方

**[全パッケージの版、宣言ライセンス、下位の依存数](docs/dependencies.md)** を `Cargo.lock` と `packages/ruvo/package-lock.json` から生成します。直接依存の理由は下表で管理しています。JSX、状態、UI ツリー、CSS の適用、レイアウト、入力判定、画面更新は Ruvo に実装しています。

## アプリと共通エンジン

| 名前 | 役割・採用理由 | 容量とメモリへの影響 | 変更する場合の境界 |
|---|---|---|---|
| serde、serde_json、base64 | 状態変更、開発用メッセージ、同梱リソースを同じ型で読み書きする | CLI は serde_json の `raw_value` で package.json の対象値だけを借用し、書式を保つ。解析コードとデータの一時領域。Base64 は 3 バイトを 4 文字に展開する | Protocol と JS の読み手を同時に更新 |
| getrandom | `crypto.getRandomValues()` などの乱数の元を、起動時に一度だけ OS から受け取る | 小さなコードと 32 バイトの値。文字処理などが既に使う版を直接参照し、Web には入れない | Engine の script モジュール内 |
| cssparser | エスケープなどを含む CSS の字句解析を任せる | 解析コードと、設定読み込み時のトークンや値 | Engine の css モジュール内 |
| unicode-segmentation | 合成文字や絵文字の途中で入力カーソルを止めない | Unicode 表と文字列をたどる処理 | 編集・省略・折り返しの試験が必要 |
| parley | フォント検索、多言語の文字整形と改行をまとめて処理する | 文字処理コード、フォント情報、整形結果のキャッシュ | TextSystem |
| vello_cpu、glifo | GPU の有無に左右されず、図形と字形を描く | ラスター化コード、画素バッファと字形キャッシュ。解像度に応じて増える | Scene を受ける Renderer |
| skrifa | 描き直す範囲を決めるために、字形が収まる枠をフォントから読む | parley と glifo が既に使う版を直接参照する。フォントごとに枠を 1 つ保持する | ruvo-render-cpu の範囲の見積もり |
| rquickjs | Android と headless に組み込める QuickJS を呼び出す | JS エンジン本体、ヒープと評価済みモジュール。C のビルドが必要 | JsEngine。Apple では OS の JavaScriptCore、Web ではブラウザの JS を使う |
| objc2、objc2-app-kit、objc2-foundation、objc2-core-foundation、objc2-core-graphics、objc2-quartz-core、objc2-ui-kit | Apple のウィンドウ、入力、画像、アクセシビリティを型付きで扱う | バインディングと OS オブジェクトへの参照。システムのフレームワークは同梱しない | 各 Apple ホストの実装 |
| block2、dispatch2 | Apple のコールバックとメインスレッドへの引き渡しを担う | クロージャーとキューに残る参照 | タイマー、通知、開発時の接続処理、iOS の画像の展開 |
| objc2-user-notifications | iOS と macOS の許可状態の照会とローカル通知に OS 標準の API を使う | 既存のロックファイル内のバインディングを直接参照する。配布版は通知を使う場合だけ受信用オブジェクトと一件分の非同期処理を保持する | [Apple の通知処理](crates/ruvo-notifications-apple) |
| objc2-core-location | macOS と iOS の許可状態の照会と、一回だけの概算の測位に OS 標準の API を使う | 既存のロックファイル内のバインディングを直接参照する。配布版は位置を使う場合だけ窓口を一つ作り、座標は保持しない | [Apple の位置取得](crates/ruvo-location-apple)。iOS と macOS で共用する |
| objc2-security、objc2-local-authentication | iOS と macOS のキーチェーンと、Touch ID、Face ID を呼び出す | objc2 系の生成済みバインディングを 2 件追加する。必要な型だけを有効にし、使わない配布版には含めない。OS のフレームワークは同梱しない | [Apple のサービス](crates/ruvo-services-apple)。通信は既存の objc2-foundation で行う |
| objc2-av-foundation | iOS で撮影画面を開く前にカメラの許可を照会し、未決定なら求める。macOS では映像の表示と一枚の撮影も行う | 許可の照会と、macOS の撮影に必要な型だけを利用。iOS の撮影は UIKit の標準画面が行う。撮影を使わない配布版には含めない | [iOS の撮影処理](crates/ruvo-shell-ios/src/ios/camera.rs)、[macOS の撮影処理](crates/ruvo-shell-macos/src/macos/camera.rs) |
| objc2-av-foundation、objc2-core-media、objc2-avf-audio | iOS と macOS で音声を AVPlayer で再生し、iOS では消音スイッチの扱いを音声セッションで決める | 音声を使うアプリだけが [Apple の再生](crates/ruvo-media-apple) を含む。再生中のプレーヤーと、同梱ファイルを書いた一時ファイルを閉じるまで保持する | ruvo-media-apple。iOS と macOS で共用する |
| objc2-image-io | macOS で画像を展開し、写真に記録された向きを読む | 展開中だけ画像の読み取り用オブジェクトを保持する。システムのフレームワークは同梱しない | [macOS の画像処理](crates/ruvo-shell-macos/src/macos/picture.rs) |
| objc2-core-haptics | iOS で機器の触覚対応を Core Haptics に問い合わせる | 能力の照会に必要な型だけを利用。音声再生やパターン作成の機能は無効 | iOS ホストの機能判定。再生は UIKit が担当 |
| jni | Android の Java と Rust 間で例外や参照の寿命を管理する | JNI 呼び出しコード、ローカル参照と必要なデータの複製 | Android の橋渡し部分 |
| windows | Windows でウィンドウ、入力、クリップボード、WIC による画像の展開を、OS 標準の Win32 と COM で扱う。winit を使わないのは、IME と UI Automation をメッセージ単位で扱うため | Windows のホストだけ。使う機能の宣言と関数の呼び出しだけで、OS の DLL は同梱しない。ビルド時間は選んだ feature の数に比例する | ruvo-shell-windows の `src/win32` |
| winit、softbuffer | Linux で Wayland と X11 のウィンドウ、入力、IME を 1 つの形で受け取り、CPU で描いた画素を共有メモリで表示する | Linux のホストだけ。画面 2〜3 枚分の共有メモリと、OS のライブラリを実行時に読み込むコード | ruvo-shell-linux のウィンドウと描画面 |
| libloading | アプリの C++ から作った共有ライブラリを、Windows と Linux のホストで実行時に開く。C++ がないアプリでは開かない。Linux では、動画と音声を使うアプリが OS の GStreamer を開くのにも使い、ビルドに開発用のファイルを求めない | 小さな読み込みコードだけ。ロックファイルに既にある版を使う | ruvo-desktop の native、ruvo-shell-linux の media |
| accesskit、accesskit_winit | 要素の役割と状態を、Linux の支援技術が使う AT-SPI に渡す | Linux のホストだけ。支援技術がつながっている間は要素の一覧を保持し、通信用のスレッドを使う | ruvo-shell-linux の accessibility |
| accesskit_windows | 要素の役割と状態を、Windows の支援技術が使う UI Automation に渡す。accesskit の木は ruvo-desktop の `accessibility` で Linux と同じ形に作る | Windows のホストだけ。支援技術がつながっている間は要素の一覧を保持する。ロックファイルに既にある版を使う | ruvo-shell-windows の accessibility、ruvo-desktop の accessibility |
| libc | `ruvo dev` のキー操作で、macOS と Linux の端末を 1 文字ずつ読む状態にする | ほかの依存が使う版と同じで、追加の取得はない。配るアプリには含めない | ruvo-cli の keys |
| console | CLI の表示言語を矢印キーで選ぶため、端末のキー入力と行の消去を OS ごとに扱う | CLI だけが使う小さなコード。配るアプリには含めない | ruvo-cli の language |
| arboard | Wayland と X11 のクリップボードの文字を読み書きする。コピーした側がデータを渡し続ける仕組みを自作しない | Linux のホストだけ。最初に使うときに接続し、コピーした文字を保持する。画像の機能は無効 | ruvo-shell-linux の Os の実装 |
| image | Linux には画像を展開する共通の OS の API がないため、PNG、JPEG、GIF、WebP を読む | Linux のホストだけ。4 形式のデコーダーと、展開中の画素 | ruvo-shell-linux の picture |
| image、base64 | Windows と Linux の `ruvo/photos` で、選んだ画像の向きを直して縮め、JPEG にする。結果を base64 にする | `ruvo/photos` を使う Windows と Linux のアプリだけに入れる。4 形式のデコーダー、JPEG のエンコーダー、展開中の画素。ロックファイルに既にある版を使う | ruvo-desktop の photos |
| zbus | 配色、コントラスト、動き、文字の大きさの設定を XDG Desktop Portal から読む。accesskit_winit が既に使う版を直接参照する | Linux のホストだけ。設定の変化を待つスレッドを 1 つ使う | ruvo-shell-linux の settings |
| ttf-parser、unicode-linebreak、unicode-bidi | Web でフォントの属性を読み、改行候補と、右から左へ書く文字の並びを求める | WASM に解析コードと表を加える。フォント読み込み中は元データを保持する | Web の文字処理 |
| unicode-linebreak（ネイティブ） | 文中の要素の余白の前後で、改行してよいかを決める。Parley には余白だけを入れる方法がなく、置いた目印が改行の判定を変えるため | 改行の表。ロックファイルに既にある版を使う | ruvo-text-parley の `inline` |
| image、base64 | headless で JPEG を読み、テストで写真のデータ URL を作る | 既存の版の JPEG 機能だけを追加し、展開を 16 メガピクセルまでに制限する。base64 は headless のテスト用 | ruvo-shell-headless の picture と once |
| png | headless の画像入出力とスナップショットに使う。CLI は配布版のアイコンの大きさを変える | headless と CLI。配るアプリには含めない。展開した画像、圧縮用領域を使う | 画像デコーダーと PNG 出力 |

[ruvo-storage](crates/ruvo-storage) はワークスペース内のクレートです。既存の `serde_json` と標準ライブラリを再利用し、外部パッケージは増やしていません。最初の操作時にネイティブの作業スレッドを 1 本作ります。受理済みの要求は最大 64 件で、辞書を読み書きする間は最大 1 MiB の JSON のほかに解析済みの文字列と処理中の値を保持します。テキストファイルは 1 件 256 KiB までで、設定の処理とは別に有効化できます。Web とヘッドレスにこの Rust 実装は組み込みません。Web はブラウザ標準の保存領域とロックを利用します。

[ruvo-host-apple](crates/ruvo-host-apple) は iOS と macOS の起動処理をまとめる内部クレートです。
両ホストが使っていた JavaScriptCore と `objc2-foundation` を引き続き使い、外部パッケージは増やしません。
保存機能を選んだ場合だけ `ruvo-storage` を参照します。macOS のテストでは既存の `tempfile` で
アプリの同梱ファイルを作り、アプリを起動せずに読み込みを検証します。
通知、位置、再生、Swift の受け口、サービスの Apple クレートも、OS から呼ばれる入口の panic 境界を共有するために参照します。外部パッケージは増えません。

## 開発時とテスト

| 名前 | 役割・採用理由 | 容量とメモリへの影響 | 変更する場合の境界 |
|---|---|---|---|
| oxc、oxc_codegen | TSX・TypeScript の高速な構文解析、変換、ソースマップ | CLI の初回ビルドと実行ファイルに影響。変換時は構文木を保持する | Compiler と設定の検査。Rust 1.97 以上が必要 |
| oxc_sourcemap | `--symbols` で、圧縮後の位置と各モジュールの位置をつないだソースマップを作る | CLI のみ。oxc_codegen が既に使う版を直接参照するので、パッケージは増えない。対応表を作るときだけメモリを使う | Compiler の trace。oxc_codegen と同じ版にそろえる |
| lightningcss | CSS の構文エラーを行と列付きで検出する | CLI のみ。検査中に構文木が必要 | Compiler の検査。alpha 版の更新時は診断を再検証 |
| typescript、@types/node | 公式の型検査、言語サービス、SDK のテスト用の型 | インストール先の開発ファイルと検査プロセスのメモリ。アプリの実行時 npm 依存は 0 | 型検査、整形、テスト |
| anyhow、clap、ctrlc | 診断に文脈を加え、引数と終了通知を共通化する | CLI の引数表と終了通知の処理。アプリには含まない | コマンド層 |
| find-msvc-tools | Windows でアプリの C++ をコンパイルする cl.exe と環境変数を、PATH の設定なしで見つける | CLI の Windows 版だけ。ロックファイルに既にある版で、下位の依存はない | CLI の native/cpp |
| notify | 各 OS の変更通知を受け取る | 開発サーバーの監視対象とイベントのキュー | ファイル監視 |
| tungstenite | 開発用 WebSocket を同期 API で処理する | 開発ホストと CLI のソケット、メッセージ用バッファ。配布接続は作らない | サーバーと DevLink |
| getrandom、sha2 | 開発接続の一時値の生成、キャッシュや成果物の内容の照合を行う | CLI の計算コードとファイル読み出し用の領域 | 接続準備とキャッシュ管理 |
| fonttools（Python） | 画像比較用の自作フォントを作り直す | 作り直すときだけ手動で入れる。通常のビルド、テスト、アプリには不要 | [生成スクリプト](crates/ruvo-render-cpu/tests/golden/make_font.py) と保存した画像 |
| tempfile | 一時プロジェクトや Android ビルド、Apple の部品と写真処理を検査する Swift テストの作業場所を隔離する | 作業ファイルのディスク容量と管理用のパス | テストとパッケージ作成 |

CLI はワークスペース内の `ruvo-engine` を参照し、Engine と同じ CSS の読み取りで未対応の箇所を `check` や `dev` の端末に表示します。判定の一覧を CLI に写さないためで、外部パッケージは増えません。リリース版の CLI は Linux x86_64 で 12,303,792 バイトから 12,584,672 バイトに 280,880 バイト増えました。ビルド時間と実行時のメモリは未測定です。

## モバイルの画面検査

[仮想端末の統合テスト](docs/mobile-testing.md) を実行する場合、iOS は Xcode 標準の XCTest とテストターゲットを生成する XcodeGen（確認した版は 2.46.0）、Android は SDK に含まれる adb、端末の UI Automator と Instrumentation を使います。入力の検査には、通常のビルドと同じ JDK と SDK で作成する一時 APK が必要です。アプリ本体や CLI への依存追加はありません。iOS では一時的にシミュレーター 1 台と Xcode のビルド用領域が必要です。XcodeGen の用途は検査用のプロジェクト生成に限られます。

## 更新手順

次の 3 つは別の検査です。1 つが成功しても、残りの確認にはなりません。

| 検査 | 分かること | 分からないこと |
|---|---|---|
| `dependencies.ts --check` | 一覧の文書が、ロックファイルと一致する | 新しい版や脆弱性の有無 |
| `verify-packaged-dependencies.ts` | 配布用の 6 構成の通常の依存に、開発用の `ruvo-dev-client` が入らない | 作った配布物の中身 |
| `verify-packages.sh`、`verify-web.ts` | 実際に作った配布物に、開発用のファイル、接続先、ソースマップなどがない | 作っていない対象の中身 |

```sh
# 一覧と構成の検査。scripts/verify.sh にも含まれる
node --experimental-strip-types scripts/dependencies.ts --check
node --experimental-strip-types scripts/verify-packaged-dependencies.ts

# 更新が要るかの確認。何も書き換えない
cargo install cargo-audit --locked
cargo audit
cargo update --dry-run --verbose
npm --prefix packages/ruvo audit
npm --prefix packages/ruvo outdated

# 取り込んだ後
node --experimental-strip-types scripts/dependencies.ts
scripts/verify.sh
scripts/verify-packages.sh web
```

更新の知らせは [Dependabot の設定](.github/dependabot.yml)で月に一度だけ受け取ります。QuickJS とほかの依存を分けた、多くて 3 件の PR が届きます。大きい版への変更は知らせず、下の表の条件で調べます。届いた PR は一覧の文書を直さないので、取り込む人が上の手順で作り直します。更新したら、ロックファイル、理由、配布物の大きさ、ビルド時間、テストの結果を PR に書きます。

## 追跡している依存

2026-12-26 に、crates.io、各リポジトリ、`cargo audit` で確かめました。

| 依存 | 今の版と経路 | 保守の状態 | 判断 | 次に確かめる条件 |
|---|---|---|---|---|
| rquickjs、rquickjs-sys と、同梱の QuickJS-NG | 0.15.0（最新）、QuickJS-NG 0.18.0。`ruvo-js-quickjs` が直接使い、Android、Windows、Linux、headless に入る | 続いている。[コードの読解による報告 27 件](https://github.com/quickjs-ng/quickjs/issues/1902)は未解決 | 更新する版がないので据え置く。同梱したコードだけを実行し、報告にあるバイトコードの読み込みを使わない | rquickjs か QuickJS-NG の新しい版、報告の更新、外から受け取った JS を実行する変更。ひと月に一度は見る |
| ttf-parser | 0.25.1（最新）。`ruvo-shell-web` が直接使う。Linux では winit、sctk-adwaita、ab_glyph、owned_ttf_parser を通る | 2026-06-28 に終了（RUSTSEC-2026-0192）。既知の脆弱性はない | 据え置く。代わりの skrifa は既に使っているが、Web の WASM の大きさと文字の幅の結果が変わるため、測ってから替える。Linux の経路は winit の更新を待つ | 脆弱性の報告、Web の文字処理の変更、winit か sctk-adwaita の更新 |
| zvariant、zvariant_derive、zbus_names | 5.15.1、5.15.1、4.3.5。zbus 5.19.0 を通り Linux だけに入る。zbus は `ruvo-shell-linux` が直接使い、accesskit_unix と atspi も使う | 2026-10-16 に zbus 6 へ統合して終了（RUSTSEC-2026-0370、0372、0371）。既知の脆弱性はない | 据え置く。accesskit_unix 0.24.2 が zbus 5 を求めるので、Ruvo だけを 6 に上げると二つの版が入る | accesskit_unix が zbus 6 に対応したとき、脆弱性の報告 |
| lightningcss | 1.0.0-alpha.72。CLI だけ | 続いている。安定版はない | 据え置く | 安定版、CSS の診断の変更 |

`cargo update --dry-run` では、範囲内の新しい版が 12 件ありました。どれも上の依存ではなく、脆弱性の警告もないので、今回はロックファイルを変えていません。TypeScript 7 と @types/node 26 は大きい版の変更なので、別に互換性を調べます。

追加・更新時は差分を確認し、対象ごとの利用機能と再配布するファイルを確認します。OS の SDK、ビルドツールやアプリが個別に読み込む素材は一覧に含まれません。個々のライブラリの独立した寄与はリンク時の最適化や共有部分の影響があるため未測定です。[実測値](docs/benchmarks.md) は成果物やプロセス単位です。

## Windows と Linux の端末機能

| 依存 | 理由 | コスト |
|---|---|---|
| `ureq` (rustls、OS の証明書) | https の通信と `Image` の取得。OS 共通の小さな同期クライアント | TLS の実装が加わる。`ruvo/network` か https の画像を使うアプリだけに入れる |
| `rfd` | OS のファイル選択の画面 (Windows の標準画面、XDG デスクトップポータル) | `ruvo/file-picker` を使うアプリだけに入れる |
| `notify-rust` | 通知の表示 (D-Bus、Windows のトースト) | `ruvo/notifications` を使うアプリだけに入れる |

## WebSocket

| 依存 | 理由 | コスト |
|---|---|---|
| `tungstenite`、`rustls` (ring)、`rustls-native-certs`、`webpki-roots` | `wss://` の接続。開発用の接続で使う版を参照し、5 つのネイティブ OS で同じ処理にする | TLS と接続の実装、同梱の証明書の一覧が加わる。`ruvo/websocket` を使うアプリだけに入れる |

## ビルド対象ごとの Rust 下限

開発と配布には `rust-toolchain.toml` の固定版を使います。通常依存の下限は共通部分が
Rust 1.90、Parley 0.14 を使う文字組み、デスクトップと各ネイティブホスト、
ヘッドレスが 1.96、OXC を使う CLI とコンパイラが 1.97 です。
コンパイラを開発依存に持つテストやベンチマークも 1.97 以上で実行します。

QuickJS の定義を同梱しない Android と Windows の GNU LLVM ターゲットでは、
ビルド中に bindgen を使います。対象の C ヘッダーとホストの libclang が必要です。
MSVC と通常の Windows GNU では引き続き生成済みの定義を読みます。

Apple では `ruvo-text-parley` が既存の `objc2` を直接使い、Core Text の書体列挙に
自動解放プールを設けます。書体一覧の初期化時だけ作ります。新たなパッケージや
他の OS の依存は増えません。
