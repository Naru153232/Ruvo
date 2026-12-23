# 変更履歴

## 0.1.0 初期開発版

最初に公開対象とする API とコマンドをまとめた版です。ストアへの配布とパッケージレジストリへの公開は行っていません。

### アプリを作る人向け

- 入力欄ごとに自動入力、確定キーの表示、大文字化、自動修正を指定できる[入力欄の補助](docs/use/input-hints.md)を追加しました。今は iOS だけが対応します。ビルドとテストは行っていません。
- 長い一覧の見えている行だけを作る [`VirtualList`](docs/api/README.md) を追加しました。行の高さは固定で、縦向きだけです。テストと画面確認は未実施です。
- 共通エンジンの入力欄に、[元に戻す操作とやり直す操作](docs/decisions/text-editing.md)を追加しました。macOS のキーとメニューから使えます。ほかのホストへの接続はホストごとに行います。
- `.velix/cache/compiler` に変換結果を保存し、`dev`、`check`、`build` の次の起動で同じ入力の変換を省きます。`check` と `build` は型検査と変換を同時に進めます。
- 共通エンジンで、[表示した文字の選択とコピー](docs/use/text-selection.md)に対応しました。CSS の `user-select` で選べないようにできます。指での選択と各ホストのメニューへの接続は未対応です。ビルドとテストは行っていません。
- 要素を深く重ねた画面で、スタックの小さいスレッドが異常終了する問題を直しました。根から 256 段を超える要素は表示せず、警告を出します。
- 入力欄で右から左へ書く文字を右に寄せ、左右のキーで見た目の向きにキャレットが動くようにしました。Web は未対応です。
- 共通エンジンに[複数行の入力欄](docs/decisions/text-editing.md) `textarea` を追加しました。改行、折り返し、行ごとの移動、欄の中のスクロールに対応します。macOS の改行と行の移動のキーから使えます。
- Engine が読めない CSS を、`velix check` や `velix dev` の端末にファイル名と行番号付きで表示します。
- [機密情報の保存](docs/use/secure-storage.md)、[生体認証](docs/use/biometrics.md)、[共有](docs/use/share.md)の SDK とテスト用の代役を追加しました。今は Web の共有だけがつながります。
- [Network.request()](docs/use/network.md) を追加しました。https の宛先と文字列をやり取りでき、中止、時間切れ、大きさの上限に対応します。今は Web だけで使えます。
- [Location.current()](docs/api/location.md) と[いまの座標](examples/location/src/App.tsx) を追加しました。Web と、Android・iOS・macOS の同梱版での許可確認、概算の位置の取得、中止、テスト用の代役に対応します。
- 文字列を指定した [`import()`](docs/compiler.md) で同梱モジュールを遅延評価できます。`velix inspect --json` の `lazyModules` に対象を表示します。
- 標準の TypeScript、TSX、CSS と独自の JSX ランタイムで画面を記述できます。実行時の npm 依存はありません。
- `View`、`Text`、`Button`、`Input`、`Image` と、`state`、`computed`、`batch`、`effect`、フックと画面情報の購読を [SDK](docs/api/README.md) に追加しました。
- [CSS](CSS_COMPATIBILITY.md) の基本的な Flexbox、変数、擬似クラス、メディアクエリ、トランジション、キーフレームと CSS Modules に対応しました。
- `display: grid` に対応しました。`fr`、`repeat()`、`minmax()`、`auto-fill` による列と行、線の番号と `span` での配置、`dense`、揃え方を使えます。範囲は [CSS 対応表](CSS_COMPATIBILITY.md) にあります。
- 画面を複数の指で押したとき、各要素の `:active` が最後の指を離すまで続きます。画面の中断やフォーカス喪失で残った押下を取り消します。
- 根の要素を別の要素に移し、その要素ごと削除すると、次の描画でエンジンが異常終了する問題を修正しました。
- `:where()` の引数がスタイルの優先順位を引き上げる問題を修正しました。
- ネイティブ版とヘッドレスで `text-align` の中央揃え、末尾揃え、両端揃えが文字や選択位置に反映されない問題を修正しました。
- 画面を隠したときにフォーカスを解除し、以前のボタンや入力欄にキー操作、長押しや変換中の文字が届く問題を修正しました。
- レイアウト部品の `Row`、`Column`、`ScrollView`、`SafeAreaView`、`Container`、`Spacer`、`Divider` を追加しました。
- `Modal`、`Dialog`、`Sheet`、`Drawer`、`Tabs`、`Select`、`DatePicker`、`TimePicker`、`Icon`、`Slider`、`Stack` を追加しました。ポインターのイベントに、通知先からの位置 `offsetX`、`offsetY` と大きさを加えました。
- `Slider` が複数の指の操作を取り違える問題、`Select` で選ぶとフォーカスが失われる問題と読み上げに選んだ値が伝わらない問題、CSS の変形をした要素で `offsetX`、`offsetY` がずれる問題を直しました。テストは行っていません。
- 複数行の入力欄の `TextArea` を追加しました。
- 四角形、円、線、文字、画像を座標で置く [Canvas](docs/use/canvas.md) を追加しました。
- `Checkbox`、`Radio`、`Switch`、`Progress`、`Spinner` を追加しました。`role` と `aria-*` の型と、すべての要素の `disabled` も指定できます。
- 要素に `center`、`gap`、`padding`、`size`、`weight` を直接指定できるようにしました。優先順位は [SDK の仕組み](docs/runtime-sdk.md) にあります。
- 数値の状態を動かす `animate` と `spring` を追加しました。停止、再開、途中終了と動きの軽減に対応します。
- [Velix Router](docs/api/router.md) を追加しました。履歴、タブ、全画面のモーダル、型付き引数、Web のリンクと履歴、戻る操作と復元に対応します。
- macOS でウィンドウとメニューにアプリの名前を表示するようにしました。Tab で移したフォーカスを VoiceOver に知らせ、診断の文字を選択した後にキー入力が届かなくなる問題を修正しました。
- iOS で、部品のオンとオフ、選択、開閉、割合と、内容の変化を VoiceOver に伝え、スライダーを増減できるようにしました。文字の大きさとコントラストの設定も画面に反映します（未検証）。
- iOS で `textarea` に改行を入れ、外付けキーボードの ⌘Z と ⇧⌘Z、3本指の操作で入力を取り消し、やり直せるようにしました（未検証）。
- iPad のトラックパッドとマウスで、スクロールと `:hover` を使えるようにしました。iOS で大きな画像を読み込む間に画面が止まらないようにしました（どちらも未検証）。
- macOS の支援技術に伝わる要素の位置が上下逆になる問題を修正しました。
- macOS の支援技術に、チェック、選択、開閉、量などの状態を伝えるようにしました。スライダーの増減、内容が変わったときの読み上げ、OS の「コントラストを上げる」設定にも対応します。
- macOS の入力欄で、「編集」メニューとキーから取り消しとやり直しができるようにしました。複数行の欄の改行と行の移動にも対応します。
- macOS のウィンドウの題名、大きさ、全画面を変える [Window](docs/use/window.md) と、メニューバーにメニューを加える [MenuBar](docs/use/menu-bar.md) を追加しました。
- macOS で、横向きに記録された写真が回転したまま表示される問題を修正しました。
- Web で読み上げ用の入力欄から編集を始めると、最初の文字を取りこぼす問題を修正しました。直接入力、選択範囲の変更、Tab 移動で同じ欄を使います。
- [読書ノート](examples/navigation/src/App.tsx) のメモを再起動後も読めるようにしました。読み込みの再試行、失敗時の下書き保持、削除前の確認を追加しました。
- [テキストファイル](docs/api/files.md) の作成、読み取り、一覧、上書き、削除に対応しました。アプリごとに保存し、同名への上書きは明示した場合だけ許可します。
- [設定と端末情報](docs/api/storage.md) を追加しました。`Storage` で文字列を保存でき、`Platform`、`SystemTheme`、`Keyboard` から表示環境を取得できます。
- [コピーと触覚](docs/api/device.md) に対応しました。押下ごとの回数制限があり、非対応・拒否・中止を区別できます。
- [通知](docs/api/notifications.md) の許可確認、申請、即時投稿を追加しました。
- [撮影とプレビュー](docs/api/camera.md) を追加しました。Android と iOS の撮影画面、またはブラウザの画像選択から一枚を表示できます。iOS は現在シミュレーター版だけを作れるため、OS の写真選択を開きます。
- [初期サンプル](docs/examples/README.md) としてあいさつ、カウンター、文字入力、動きの比較、読書ノート、画面の配色、和の色見本、星を結ぶ、お茶の時間、旅の一枚を用意しました。
- `velix dev` のターミナルに、各端末の `console` と例外を[端末の名前付き](docs/dev-update-flow.md)で表示するようにしました。例外には元のソースの位置と呼び出しの一覧を付け、ボタンを押したときなどの例外も開発中の画面に表示します。
- 状態を変えたとき、その値を読んだコンポーネントだけを[再評価](docs/decisions/partial-update.md)するようにしました。描画中に状態ではない変数を読む部品は、ほかの状態の変更では更新されなくなります。
- 描画、計算値、`effect` が失敗した後、原因の状態を直すと更新が再開するようにしました。後始末や副作用の一つが失敗しても、残りを実行します。
- `computed` の結果が変わらないとき、それだけを読む `effect` を再実行しないようにしました。
- `onInput` が失敗したとき、入力欄がアプリの値に戻らない問題を修正しました。
- `useViewport()` から OS の文字サイズの倍率と高コントラストの設定を読めるようにしました。

- `<Text {...props} key="a">` のように、属性の展開より後に `key` を書いても表示できるようにしました。
- 名前のない `export default () => { … }` の中の `state` と、`state(0) as any`、`satisfies`、`!` を付けた `state` も、保存後に値を引き継ぎます。
- モジュール直下の `for await`、デコレーター、先頭の `#!` を、実行時ではなく変換時のエラーとして知らせます。`state` と同じ行にあるエラーの列のずれを直しました。
- 配布用の JavaScript から、再読み込み用のコンポーネント識別子、`state` の変数名キー、依存パッケージの `sourceMappingURL` を除きました。

- コンポーネントの中の `effect` と `computed` は、state とファイル直下の値だけを使う場合、関係のない再描画で作り直さなくなりました。属性やローカル変数を使うものは、今までどおり描画のたびに作り直します。

- 入口のファイルに画面を返す関数の default export がない場合と、クラスを default export した場合に、`velix check` と `velix build` がエラーで止まり、`velix dev` は端末に注意を表示します。これまでは何も表示されず空の画面になっていました。

### 開発・検証向け

- コンパイラの全変換で、スクリプトと CSS を import の探索より前に[まとめて変換](docs/compiler.md)します。複数のスレッドも使えますが、測定した 4 コアの環境ではスレッドの数による差はありませんでした。
- コンパイラが変換結果を[ディスクに保存](docs/decisions/compiler-cache.md)できます。入力、エントリの指定、コンパイラが変わった結果や壊れた保存ファイルは使わずに変換し直します。
- `velix inspect` に [固定・動的な JSX の内訳](docs/compiler.md) を追加しました。同じ表示を保つ末端の再利用とキー付きリストの照合を改善し、[両 JS エンジンでの測定](BENCHMARKS.md) を追加しました。

- `velix` からの名前付き import を分け、数値補間を使わないサンプルから `velix/animation` を除きました。[機能の選択](docs/decisions/features.md) と [容量の測定](docs/verification.md) に条件を記載しています。
- iOS で描画面全体が入力欄として認識され、個々のボタンや文字が支援技術から見えなくなる問題を修正しました。編集中は入力先の位置と名前を公開します。
- [仮想端末の画面検査](docs/mobile-testing.md) にカウンター、文字入力、読書ノート、配色設定、和の色見本、[星を結ぶ](examples/touch/src/App.tsx) を追加しました。2 本指の同時操作、日本語の変換範囲と絵文字の削除も検査します。
- [配布用の機能選択](docs/decisions/features.md) を追加しました。`velix inspect --json` で必要な設定、ファイル、触覚、通知、撮影を確認できます。
- [キャッシュ](docs/setup-and-cache.md) に `--usage` と `--prune` を追加しました。種類ごとの最新を残し、古いホストの整理候補を確認できます。実行には `--apply` が必要です。
- 開発中もアプリが使う SDK のモジュールだけを変換し、保存後の追加と削除を差分で送ります。
- 画面なしの開発ホストで、一度だけのタイマーが終わった後も待ち時間が 0 のままになる問題を修正しました。
- 開発時のモジュール更新が成功したときに、以前のタイマーと購読を解除し、削除した状態を処分します。失敗した場合は直前のモジュールを再利用します。
- `create`、`init`、`dev`、`setup`、`doctor`、`devices` とホストのキャッシュを追加しました。macOS、Web、iOS シミュレーター、Android エミュレーターの同時起動に対応しました。
- 型検査、差分変換、状態を保つ更新、診断表示、修正後の復帰に対応しました。設定は [velix.config.ts](docs/api/configuration.md) で指定できます。
- `check`、`lint`、`format`、`test`、`inspect`、`benchmark`、`build`、`clean`、`cache`、`version`、`upgrade` の [CLI](docs/cli.md) を用意しました。
- 開発接続を含まない Web 一式、Apple の .app、Android APK を作成できます。Android はローカルで Rust と Java のホストを再利用し、16 KB ページの整列を検査します。

### 互換性

初版のため、以前の公開版からの移行手順はありません。0.x 系では API、開発用プロトコル、キャッシュ形式が変わることがあります。破壊的な変更はこの履歴に記録します。`velix upgrade` は生成した SDK 型が対象です。CLI の更新は [導入手順](docs/getting-started/README.md) に従います。

[対応環境](PLATFORM_SUPPORT.md) ・ [実測](BENCHMARKS.md) ・ [今後の計画](ROADMAP.md)
