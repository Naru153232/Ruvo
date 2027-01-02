# 変更履歴

## 未公開

- `ruvo dev` の[エラー表示](dev-update-flow.md#ログと例外)に、エラーの全文をクリップボードに写す「コピー」ボタンを足しました。ビルドと画面では確認していません。
- 0.1.27 でアプリの型検査が失敗する問題を直しました (OS の表示の型に `month` を追加)。

- iOS の [Toolbar](use/toolbar.md#ios-の標準の帯) の上下の帯を、中身がボタンだけのときは OS の標準の `UINavigationBar` と `UIToolbar` にしました。`native={false}` で以前の表示になります。ビルドとテストはしていません。
- 年と月を回して選ぶ [MonthPicker](use/select.md#monthpicker) を足しました。値は `YYYY-MM` です。iOS 17.4 以降は OS の年月の輪を下から出し、ほかは Ruvo の回す一覧を開きます。ビルドとテストはしていません。
- `ComboBox` の候補を閉じる時、`Tab` と `BottomTab` の内容を切り替える時、`TreeView` の枝を閉じる時の退場を、アプリの CSS (`.ruvo-combo-list.ruvo-leaving`、`.ruvo-tab-pane.ruvo-tab-leaving`、`.ruvo-tree-row.ruvo-leaving`) で指定できるようにしました。指定しなければ、これまでどおりすぐに消えます。ビルドとテストはしていません。
- iOS のガラスより手前の面を作れなかったときは、同じ内容でも次の描画で作り直すようにしました。ビルドと実機の確認はしていません。
- ネイティブの[画像](use/image.md)を、表示する大きさに合わせて縮めて持つようにしました。拡大したときは元のファイルから展開し直し、画面外の画像は合計の上限を超えたら手放します。ビルドとテストはしていません。
- スクロールバーが消えるまでの時間とキャレットの点滅を、[CSS の変数](use/animation.md#css-の動きではない時間)で変えられるようにしました。既定の動きは変わりません。持ち上げた行や OS が動かすシートなどの停止は、アプリが基本のクラスの動きを変えても必ず効きます。ビルドとテストはしていません。
- [部品の動きをアプリの CSS で変えられる](use/animation.md#部品の動きを-css-で変える)ことをまとめ、閉じる動きを固定の時間ではなく終了の通知で待つようにしました。`Modal`、`Dialog`、`Drawer`、`Sheet`、`BottomSheet`、`Popover`、`Tooltip`、メニュー、通知、`Accordion`、`Animated`、`SplashView`、画面の移り変わりが対象です。CSS の `animation` `transition` の終了と取り消しを受け取るイベントも足しました。ビルドとテストはしていません。
- QuickJS のメモリと実行時間に上限を設けました。停止した後は前の画面を保ち、開発版は次の更新で、配布版は Windows、Linux、Android で自動で再起動します。ビルドとテストはしていません。
- [Popover](use/popover.md) のガラスの面にも、指す要素へ向くしっぽを上下左右に出すようにしました。`Select` の一覧とメニューは `ContextMenu` のドロップダウンと同じ仕組みになり、押した位置ではなく欄の下か上に開きます。重ねて押したときや遅い測定の応答で、二重に開いたり通知が重なったりする問題を直しました。ビルドとテストはしていません。
- iOS 26 以降の OS のタブバーでは、[下タブの `accessory`](use/bottom-tab.md#検索バーの上の欄横のバー) の場所とガラスを SwiftUI の `tabViewBottomAccessory` が作るようにしました。ビルドと実機の確認はしていません。縮小 (`minimizeBehavior`) は引き続き Ruvo が描きます。
- [TreeView](use/tree-view.md#出るときの動き) の行が、表示されるときと枝を開いたときに動いて現れるようにしました。ビルドとテストはしていません。
- [下タブの `accessory`](use/bottom-tab.md#検索バーの上の欄横のバー) を SwiftUI の `tabViewBottomAccessory` に合わせました。**互換性のない変更が 2 つあります。** `placement` の `"above"` は `"expanded"` になりました。`minimizeStyle` の既定は `"hide"` から `"compact"` になりました (以前の動きは `minimizeStyle: "hide"`)。欄と縮小した行は常にガラスになり、`minimizeBehavior` に `"onScrollUp"` と `"automatic"` を足しました。ビルドとテストはしていません。
- [VirtualList](use/virtual-list.md#高さと行の大きさを-css-で決める)、`SectionList`、[ReorderableList](use/reorderable-list.md) は、CSS の class や親で決まった高さを実測して仮想化します。`ReorderableList` は `height` を省いても、高さが決まれば一覧の中でスクロールします。`DataTable` と `TreeView` の件数が多いときの高さは CSS で変えられます。画面と実機では確認していません。
- [公開設定](use/public-env.md#以前のアプリの移行)は既存アプリでも名前の登録が必要です。`publicEnv` または互換用の `secretEnv` に登録した名前を `ruvo/env` と `import.meta.env` から読めます。どちらも参照した値は配布物から取り出せます。
- [`ruvo update`](cli.md#自動更新とオフライン) で、SDK と同じ版を使う別の依存やアプリ自身の版を書き換える問題を直しました。ヘルプを開いても本体は更新しません。依存の更新に失敗したときは、再試行する前に確認するファイルを表示します。
- スクロール中に行が消えたり、端数のある行の間に隙間ができたりする問題を直しました。描画面のメモリを抑え、長くスクロールしても読み上げ用の位置を定期的に更新します。
- npm のモジュールにある共有データが、ファイルの大きさやキャッシュの有無で別々になる問題を直しました。開発中のコード更新が失敗しても、直前の画像と遅延読み込みの状態を保ちます。
- 画面から外れた部品のイベント購読と動画、PDF の後処理を修正しました。`VirtualList` の重複した末尾通知と、高さが変わった後に先頭へ戻っても通知されない問題を直しました。
- iOS と macOS の [`Photos.pick`](use/photos.md) は、選んだ写真を順番に変換して合計サイズを確認します。1 枚でも読み込みや変換に失敗すると、選択全体が `corrupt` で失敗します。
- [MapView](use/map.md) をすべての OS で使えるようにしました。MapKit のない OS は OpenStreetMap のタイルが既定で、`provider` で Google やほかのタイルの提供元も選べます (Apple も同じ)。ビルドとテストはしていません。
- [部品の中まで CSS で変えられる](use/parts.md)ようにしました。`::placeholder`、`::selection`、`scrollbar-color`、`canvas` の色の `var()` に対応し、`Tab.View`、`Pager`、`Markdown`、ネイティブスタックに部分の指定を足しました。`BottomSheet` の指定が OS のシートで効かない問題、`Avatar` と `Skeleton` の既定の大きさと色が CSS より優先される問題も直しました。ビルドと画面では確認していません。
- [Tabs](use/tabs.md)、`NativeBottomTab`、`NativeBottomTabs` を非推奨にしました。次の版で削除します。`Tabs` は [Tab.View](use/tab.md) に、ほかの 2 つは [BottomTab か BottomTabs](use/bottom-tabs.md) の `appearance="glass"` に置き換えてください。ビルドとテストはしていません。
- ドロップダウンメニューの出る位置は、既定で OS が決めるようにし、`placement` で側を指定できるようにしました。iOS の `ContextMenu` は `preview` を指定しても OS のメニューで出し、Ruvo が描くプレビューの後ろは、ぼかさず暗くするだけにしました。ビルドとテストはしていません。
- [GlassPanel](use/glass-panel.md) を非推奨にしました。次の版で削除します。[GlassView に見出しを置く](use/glass-view.md)書き方に置き換えてください。
- iOS と Android で [ContextMenu](use/context-menu.md) を長押しすると、押した要素のプレビューを浮かせてメニューを出すようにしました (iOS は OS の標準のメニュー)。`mode="dropdown"` はそのまま、その場で開きます。ビルドと画面では確認していません。
- [データベース](use/database.md)で別の実行環境の変更を取り込むようにしました。同じ本文を条件にできる [ファイルの保存](api/files.md)を追加し、不完全な表は変更せずにエラーを返します。
- 配布用の通信と画像の展開を、画像の指定と [`remoteImages` 設定](api/configuration.md)から選びます。Android の通信権限を複数の機能が使う場合も宣言は 1 件です。
- 開発中の再接続で古い CSS とタイマーを手放し、Web で `R` による初期化が重なる問題を直しました。
- メニューや警告で表示時の操作を使い、表示に失敗したあとも直前の画面の処理を保つようにしました。
- 画面移動時のガラス描画を直し、背景のぼかし、同じ画像の表示、ファイルの保存、計測の待ち処理で使うメモリを減らしました。
- `WheelPicker` や `TimePicker` の回す一覧、候補の一覧の中で動かしても、後ろのページや `BottomSheet` が動かないようにしました。CSS の `overscroll-behavior` に対応しました。`TimePicker`、`DatePicker`、`DateTimePicker` の[部分の指定](use/parts.md)は、開いた面の中まで届きます。ビルドとテストはしていません。

## 0.1.0 初期開発版

- Android の配布版の起動を短くする変更を入れました。共有ライブラリの読み込み、JS の評価、フォントの検索を、画面を組み立てている間に別のスレッドで進めます。OS の部品の大きさは前に測った値を使い、最初の画面を続けて二度描くのもやめました。ビルドと計測はしていません。
- [GlassContainer](use/glass-container.md) の中の近いガラスが、すべての OS でつながるようにしました。iOS 26 と macOS 26 では、重ねたガラスがつながらないのを直しました。ビルドとテストはしていません。
- 出る・消える・繰り返しの動きを付ける [Animated](use/animation.md) を追加しました。ビルドとテストはしていません。
- `ruvo dev` のエラー表示を作り直しました。iOS、Android、macOS、Windows は「再読み込み」と「閉じる」のある OS の警告で出し、Web と Linux は画面全体に出します。ビルドと画面では確認していません。
- `ruvo dev` の iOS と macOS で、画面に出るエラーの説明に OS の部品が重なって読めなくなるのを直しました。ビルドと画面では確認していません。
- `ruvo dev` の `R` は、コンパイルからやり直してアプリを起動し直すようにしました。ビルドとテストはしていません。
- iOS 16 以降の `BottomSheet` を OS の標準のシートにしました。`native={false}` で Ruvo の描画に戻ります。ビルドと画面では確認していません。
- 自分で書いたネイティブの関数を、[クラス名.関数名()](use/native-code.md) で呼べるようにしました。別の C++ のファイルに同じ名前の型があると、エラーで知らせます。ビルドとテストはしていません。
- iOS 26 の iPhone で、`ActionSheet` が細い吹き出しになり、やめるボタンと下からの動きがなくなるのを直しました。ビルドと画面では確認していません。
- `BottomSheet`、`Sheet`、`Drawer`、`Dialog`、`Modal` の出入りを短くし、出る動きは OS のシートに近い曲線にしました。`Tooltip` は 300ms で出ます。ビルドと画面では確認していません。
- iOS の OS のタブバーで、ガラスの後ろに白い帯が出るのを直しました。画面では確認していません。
- iOS の Ruvo が描く下タブの通知バッジを、絵柄の右上に重ね、地の色の縁を付けた小さめの形にしました。画面では確認していません。
- iOS の Ruvo が描く下タブで、見出しがあるときは、各タブを space-between のように並べます。画面では確認していません。
- 下タブで、24px より小さいアイコンが左上に寄り、見出しと中心がずれるのを直しました。画面では確認していません。
- iOS の Ruvo が描く下タブで、通知のバッジを大きくし、上の線から離しました。画面では確認していません。
- iOS の OS のタブバーで、`labels` を切り替えても見出しが消えないのを直しました。
- iOS で `BottomTab` と `BottomTabs` に `appearance="standard"` と書くと、平らなバーを Ruvo が描くようにしました。これまでは `glass` と同じガラスの見た目でした。
- React Native と同じ名前の [TouchableOpacity と TouchableHighlight](use/touchable.md) を追加しました。押している間の透明度を `activeOpacity`、背景色を `underlayColor` で指定できます。画面と実機では未確認です。
- iOS で、`Router` の画面の追加と戻りを UIKit のアニメーションにしました。時間と動き方は OS の既定のばねです。`Router` が画面全体を占めていて、動きや長さを指定していない場合が対象です。指で戻す操作は、これまでどおり SDK が動かします。シミュレーターで確かめました。実機では未確認です。
- iOS で、移り変わる画面をボトムタブより手前に重ねるようにしました。これまでは動きの間だけ、タブバーが画面の上に残っていました。画面の中の OS の部品は画面と一緒に動きます。シミュレーターで確かめました。実機では未確認です。
- CSS の照合で、要素のクラスに関係するルールだけを調べるようにしました。画面を開く時と戻る時の引っかかりが短くなります。
- iOS で、画面の移り変わりと指で戻す操作を OS のレイヤー (Core Animation) で重ねるようにしました。画面の画素は一度だけ描き、動きの間は位置だけを変えます。シミュレーターで確かめました。実機では未確認です。
- 画面を開く時と指で戻す時に、下の画面が一瞬白くなってから現れる不具合を直しました。
- 画面の移り変わりや指で戻す操作が重くなる不具合を直しました。`style` やほかの要素の条件に使わないクラスを変えたときは、中の要素のスタイルを計算し直しません。iOS のシミュレーターで確かめました。実機では未確認です。
- `ruvo/native-stack` の見出しが内容の後ろに隠れ、戻るボタンが出ない不具合を直しました。
- `ruvo dev ios` と `ruvo dev android` で、エンジンの準備と起動のときに端末の名前を表示するようにしました。例: `ios (iPhone 16 Pro) のエンジンを準備します`。実機と画面では未確認です。
- iOS と Android で、OS が表示する [Slider](use/slider.md) や `Switch`、ボタンなどの上から指を動かしても、後ろの一覧がスクロールするようにしました。部品が使う向きの動きは、これまでどおり部品が受けます。実機では未確認です。
- 引いて開いた行など、`transform` で動かした要素の読み上げの枠が、元の位置のままになる不具合を直しました。
- iOS の [Slider](use/slider.md) で、帯を押しても値が変わらない不具合を直しました。実機では未確認です。
- 指で動かす部品と重ねる部品の動きの不具合をまとめて直しました。主な部品は Web の画面で確かめ、実機では未確認です。
	- 引いている途中で触れた要素が消えると、離したことが伝わらず、[SwipeActions](use/swipe-actions.md) の行などが途中で止まる不具合を直しました。開いた行は、外側に触れても閉じます。
	- [Pager](use/pager.md) と `pagingEnabled` の一覧が、中に縦の一覧があるとき、指を取られたとき、画面を回したときに、ページの途中で止まる不具合を直しました。`onChange` はページに止まってから呼び、`index` を変えなければ元のページに戻ります。`onMomentumScrollBegin` と `onMomentumScrollEnd` は、ページなどへの吸着でも呼びます。
	- `onScroll`、`onMomentumScrollBegin`、`onMomentumScrollEnd` は、React Native と同じく、動いた要素だけに届くようにしました。中の一覧の位置は、外側の `ScrollView` に届きません。
	- 指の小さな揺れで、SwipeActions と BottomSheet の中のボタンが押せない不具合を直しました。
	- 重ねる部品の背景を押すと外側の部品も反応する不具合と、背景を動かすと後ろの一覧が動く不具合を直しました。通知はキーボードの上に出ます。
	- [Slider](use/slider.md) を引くと外側の行が開く、[ReorderableList](use/reorderable-list.md) で引いている間に項目が増減すると別の行が動く、[SplitView](use/split-view.md) の境目が逆に動く、[Pressable](use/pressable.md) の押した見た目が残る、[Select](use/select.md) や [ColorPicker](use/color-picker.md) が無効にした後で勝手に開く、などの不具合を直しました。
	- macOS で押したままメニューが開いたときと、Android で離した通知が届かなかったときに、押した状態が残らないようにしました。
- iOS の [PasteButton](use/system-button.md) が空白になり、押せないことがある不具合を直しました。シミュレーターで、コピーした文字が届くことを確かめました。実機では未確認です。
- [TreeView](use/tree-view.md) の行を、支援技術に階層のある一覧として伝えるようにしました。`role` に `tree` と `treeitem` を指定できます。読み上げの実機では未確認です。
- iOS の検索欄と、macOS の検索欄、候補つきの入力欄、日付の欄を編集し始めたときに、前の入力欄のフォーカスが残る不具合を直し、キーボードに隠れない位置へ画面を動かすようにしました。実機と画面では未確認です。
- [WebView](use/web-view.md)、[MapView](use/map.md)、[PdfView](use/pdf-view.md)、[ファイルのプレビュー](use/preview.md)、[Apple でサインイン](use/apple-sign-in.md)を追加しました。iOS と、一部は macOS、Android、Web で使えます。iOS のシミュレーターで WebView、地図、PDF の表示を確かめました。実機では未確認です。
- `ruvo dev ios` の開発用アプリでも、OS のタブバー、ガラスの板、SF Symbols、評価の依頼、端末の状態を使えるようにしました。`ruvo dev macos` でも端末の状態を使えます。実機では未確認です。
- macOS の配布版で、`ruvo/system` だけを使うと端末の状態が組み込まれない不具合を直しました。
- macOS のホストで、日付と時刻の埋め込み、色、選択、計器、星の評価、ボタン、候補つきの入力欄、検索欄、貼り付けを AppKit の部品で表示できるようにしました。起動までを確認し、見た目と操作は未確認です。
- macOS だけの機能を使う [`ruvo/mac-os`](use/mac-os.md) を追加しました。ツールバー、メニューバーの項目、Dock の印と進み具合とメニュー、色と書体のパネル、印刷を使えます。[SymbolView](use/symbol-view.md) と [GlassPanel](use/glass-panel.md) は macOS の配布版でも、[GlassView](use/glass-view.md) は macOS 26 以降で、OS の表示になります。画面では未確認です。
- [npm ライブラリ](use/npm-libraries.md)で使える範囲を広げました。どの OS でも `fetch`、`XMLHttpRequest`、`URL`、`TextEncoder`、`crypto` などブラウザ標準の機能と、`Buffer`、`stream`、`crypto`、`http` などの Node.js の機能を使えます。axios や uuid がそのまま動きます。アプリのコードからも `fetch` などを呼べ、型も付きます。
- 設定に [`allowHttp: true`](use/network.md#http-で通信する) を書くと、`http://` と `ws://` で通信できるようにしました。LAN の機器や手元のサーバーにつなぐときに使います。Node.js の `http` は、宛先の形式を省くと `https://` ではなく `http://` につなぎます。
- `Switch`、`Slider`、`Progress`、`Spinner`、`Checkbox`、`Radio`、`SegmentedControl`、`Stepper`、`PageControl` を、OS に部品がある iOS、macOS、Android ではその部品で表示するようにしました。`native={false}` でこれまでの表示になります。Ruvo が描く部品にも動きを付け、`Spinner` は回る輪にしました。実機では未確認です。
- OS の表示を使う [Alert、ActionSheet、promptDialog](use/feedback.md)、[MenuButton](use/context-menu.md) を追加し、`ContextMenu`、`Select`、`DatePicker`、`TimePicker` も OS のメニューと選択画面を開くようにしました。実機では未確認です。
- 画面の構造の部品として [Label、Link、ShareLink](use/label.md)、[FormSection、LabeledContent、GroupBox](use/form-section.md)、[Toolbar、ControlGroup、EmptyState](use/toolbar.md)、[TreeView](use/tree-view.md)、[DataTable](use/data-table.md)、[SplitView](use/split-view.md)、[ViewThatFits と TimelineView](use/view-that-fits.md)、[ReorderableList](use/reorderable-list.md)、[Chart](use/chart.md) を追加しました。Web の画面で確認し、実機では未確認です。
- [BottomSheet](use/bottom-sheet.md)、[SwipeActions](use/swipe-actions.md)、[Popover と Tooltip](use/popover.md)、[Pager](use/pager.md)、[Avatar、Badge、Chip、Card、Accordion、FloatingButton、SearchBar](use/display.md) を追加しました。
- [ウィジェット](use/widgets.md)を、`src/index.ts` の `registerWidget()` で登録する形にしました。渡す部品から `<WidgetElement>` を必要な数だけ返し、名前と大きさを要素ごとに書きます。部品は画面と別に動き続け、`useState` と `useEffect` も使えます。0.1.18 の `<Widget>` はなくなったので、`<WidgetElement>` に替えて登録する部品へ移してください。
- ウィジェットの更新の遅れを減らしました。16 個ほどを超えて同時に変わると一部が次の操作まで更新されない問題を直し、Android では保存を待たずに表示し、iOS と macOS ではアプリを離れるときにも描き直しを頼みます。
- ウィジェットの 8 個までの制限をなくしました。Android では種類を順番ではなく名前で区別するようにしたため、前の版で置いたウィジェットは一度置き直してください。iOS、macOS、Android のビルドは 23 個で確認し、画面は未確認です。
- `ruvo dev` の実行中に、`r` で再読み込み、`R` でアプリの起動し直し、`c` で再コンパイル、`q` で終了できる[キー操作](cli.md#実行中のキー操作)を追加しました。iOS のシミュレーターでは未確認です。
- [CSS](css-compatibility.md) で部分対応だった項目をすべて対応にしました。複数の背景画像と `url()`、`@layer`、`@import` と `@media` の条件、`vertical-align`、`text-decoration` の種類と色、縦横を分けた `border-radius`、`perspective` と `rotateY()` などの奥行きのある変形を使えます。実機とブラウザの画面では未確認です。
- Linux で [Video](use/video.md) と [Audio](use/audio.md) を使えるようにしました。OS に入っている GStreamer を実行時に読み込みます。仮想の画面で合成した動画の再生を確認しました。
- Windows で [Video](use/video.md) と [Audio](use/audio.md) を使えるようにしました。OS の Media Foundation で再生します。コンパイルだけを確認し、再生と画面は未確認です。
- `ruvo/contacts` と `ruvo/calendar` (予定) を Android でも使えるようにしました。実機では未確認です。
- `ruvo/background-tasks` を Android でも使えるようにしました。OS の JobScheduler を使い、画面のないときに始まった分は次に開いたときに実行します。実機では未確認です。
- アプリを開き直した直後に、前の画面の保存と重なって「処理が混み合っています」になることを減らしました。
- Windows で、WebSocket の送受信が最大 15 秒遅れることのある不具合を直しました。
- 公開してよい設定を `.env` から読み、`import.meta.env.RUVO_PUBLIC_…` で使えるようにしました。
- `ruvo init` は SDK を CLI と同じ版にします。公開されている SDK が古くても、作った直後のアプリは型検査を通ります。
- Node.js の型と SDK の `performance` の型が競合しないようにしました。

- Web の配布版でホストの JS と CSS も圧縮し、Linux の配布版の C++ から内部の名前と絶対パスを除きました。圧縮しても `/*! */` と `@license` の表記は残します。
- `ruvo build --symbols <フォルダー>` で、エラーの位置を元の行に戻す対応表を配布物とは別に作れるようにしました。
- すべての部品で、React Native の `View` と同じ名前の共通の [props](use/view.md)（`onLayout`、`hitSlop`、`pointerEvents`、Responder、`accessibility*` など）を使えるようにしました。[Pressable](use/pressable.md) と [PanResponder](use/pan-responder.md) も追加しました。画面と実機では未確認です。
- 共通の API キーをサーバーに置き、利用者ごとの短期の認証情報だけをアプリで使う[ガイド](use/credentials.md)と例を追加しました。
- CLI の表示と `ruvo init` の雛形の文を、中国語、韓国語、スペイン語など 15 言語に追加で対応しました。
- `ruvo create` を削除し、`ruvo init` にまとめました。
- `ruvo init` の最初の画面を CSS Modules（`App.module.css`）の書き方にしました。
- `ruvo init` の最初の画面に、`src/assets/` のきつねのマスコットとロゴを表示します。
- `ruvo init` で作るアプリは、部品と型を `types/` に写さず、npm パッケージ `ruvo`（`node_modules/ruvo`）から使うようにしました。
- `ruvo init` の最初の画面を、ウェブページを開くボタンのある明るい・暗い配色の画面にしました。
- 2 回目からのビルドを速くしました。型検査は変わった部分だけを調べ、アプリの C++、Java/Kotlin、Swift は入力が同じなら[前回の結果を使います](setup-and-cache.md)。
- アプリが使う外部ライブラリ (Android の Maven、Windows の NuGet) を `dependencies` で指定できるようにしました。
- ネイティブの関数の引数にコールバックを渡せるようにし、Kotlin の `suspend` と、Web のカスタム要素の部品 (`webElement`) に対応しました。
- `Suspense`、`lazy()`、`createResource`、`useResource().read()`、`Skeleton` を追加。
最初に公開対象とする API とコマンドをまとめた版です。ストアへの配布とパッケージレジストリへの公開は行っていません。

### アプリを作る人向け

- iOS で、リンクを使わずに起動したアプリが直後に終了する不具合を直しました。
- `filter` の `blur()` と `drop-shadow()` が、画面の外や切り抜かれた部分の中身からも届くようにしました。要素がスクロールで隠れた直後に、影だけが急に消えることがなくなります。
- `<svg>` と SVG ファイルが、枠の比が違っても引き伸ばされず、ブラウザと同じように収まるようにしました。中の要素の `style` に書いた `opacity` と `transform`、新しい色の書き方も使えます。
- CSS の色に `oklch()`、`oklab()`、`lch()`、`lab()`、`hwb()` を使えるようにしました。これらを含むグラデーションは、ブラウザと同じように Oklab で混ぜます。
- 描画をブラウザーに合わせました。辺ごとに色の違う枠線が角丸に沿い、`outline` は子に隠れず、`filter: drop-shadow()` のぼかしの強さと、回転した要素での向きを直しました。Canvas の複数行の文字は行ごとに `align` に合わせ、`rect` の `join` も効きます。
- `TimePicker` と `DatePicker` で、候補にない今の値も表示するようにしました。Windows と Linux で、本文のない POST を `content-length: 0` で送ります。
- `animation-play-state: paused` で止めたアニメーションが、再開すると止めた所から続くようにしました。`display: none` の間は中の要素を動かさず、見せるとアニメーションを始めから動かします。途中で何度も逆向きにした `transition` の長さも、ブラウザーと同じにしました。
- `white-space: pre` などで、末尾の改行が空の行を増やす、タブが空白 1 つの幅になる、`text-overflow: ellipsis` で 2 行目からが消える、の 3 つを直しました。
- 0.5 秒を超えて押してから離しても、`onLongPress`、`onContextMenu`、文字の選択のどれにも使われなければ `onPress` が届くようにしました。慣性や端からの戻りで動いている一覧に指で触れたときは、止めるだけで行を押しません。
- `export default` したカスタムフックや、普通の関数として呼んだ大文字の関数の `state` と `computed` が、呼び出し側や別の呼び出しと混ざらないようにしました。
- 循環する `export *`、変換が使う内部の名前 (`__import` など) と同じ名前の宣言を、標準の TypeScript と同じように動かします。`accessor` フィールドと `using` は変換時のエラーになります。
- `<svg>` と npm のアイコンの `width` と `height` が、親の幅に広がらず、指定した大きさになるようにしました。CSS で書いた大きさがあれば、そちらを優先します。
- アプリの Java と Kotlin を Android 向けにビルドできない問題を直しました。
- `src` に書いた Swift と Java/Kotlin の UI 部品を、[TSX の部品として使える](use/native-code.md#ネイティブの-ui-部品を-tsx-で使う)ようにしました。Windows は C++ の Win32 のコントロールを使えます。ビルド、テスト、実行は行っていません。
- 配布版を小さく、ビルドを短くしました。標準の設定を容量寄り(fat LTO、`panic = "abort"`)に変え、使う形式の画像処理だけを入れ、素材を Base64 にせず同梱します。Linux のカウンター(4 コアのクラウド環境)では、標準の配布版が 23.9 MB から約 9.0 MB、初回ビルドが 188 秒から約 164 秒になりました。Android、iOS、macOS、Windows の容量と時間は測っていません。
- `src` に置いた Swift、Java、Kotlin、C++ を、[設定なしで import して呼べる](use/native-code.md)ようにしました。`ruvo/background-tasks` は macOS、Windows、Linux でも使え、Windows は閉じても動かし続けられます。ビルド、テスト、実行は行っていません。
- `lucide-react` や `react-icons` など、[npm のアイコン集](use/icon-libraries.md)をインストールして import するだけで、すべてのホストに同じ絵柄を表示できるようにしました。TSX に `<svg>` を直接書くこともできます。使った絵柄だけがアプリに入ります。ビルドとテストは行っていません。
- `ruvo/video` の [Video](use/video.md) 部品で、同梱した mp4 と https の動画を要素の位置に表示できるようにしました。iOS、Android、macOS、Web に対応し、OS の再生表示を描画面に重ねる仕組みは後で WebView にも使います。ビルド、テスト、再生の確認は行っていません。
- [通知](api/notifications.md)の日時指定、取り消し、バッジ、押したときの受け取りに対応しました。押すと、OS のリンクと同じ経路で画面が開きます。ビルドとテストは行っていません。
- [触覚](api/device.md)に選択、成功、注意、失敗を追加し、Mac の感圧トラックパッドに対応しました。ビルドと動作の確認は行っていません。
- [Clipboard](use/clipboard.md) で文字列の読み取りと、PNG 画像の読み書きができるようになりました。ビルドと動作の確認は行っていません。
- [FilePicker](use/file-picker.md) で、利用者が選ぶファイルを読み、書き出せるようにしました。iOS、macOS、Android、Web が対象です。ビルドと動作の確認は行っていません。
- macOS の同梱版で [Camera.capture()](api/camera.md) に対応しました。ウィンドウのシートで映像を見ながら一枚撮れます。`Camera` を使うアプリだけにカメラの処理と利用目的の文が入ります。テスト、ビルド、画面確認は行っていません。
- `FileSystem.readBytes()` と `writeBytes()` で、画像などのバイト列をアプリ専用の領域に保存できるようにしました。ビルドと動作の確認は行っていません。
- `ruvo/device` の [Audio](use/audio.md) で、同梱した音声ファイルと https の音声を再生できるようにしました。iOS、Android、macOS、Web に対応し、使うアプリだけに再生の処理と Android の通信の権限が入ります。ビルド、テスト、再生の確認は行っていません。
- iOS の入力欄で、長押しの選択と、切り取り、コピー、貼り付けのメニューに対応しました。ビルドとテストは行っていません。
- Win32 で動く [Windows のホスト](../crates/ruvo-shell-windows/README.md) を追加し、`ruvo dev windows` と `ruvo build windows` につなぎました。日本語入力は IMM32、読み上げは UI Automation でつなぎました。Windows の環境がないため、ビルド、テスト、画面の確認は行っていません。
- Wayland と X11 で動く [Linux のホスト](../crates/ruvo-shell-linux/README.md) を追加し、`ruvo dev linux` と `ruvo build linux` につなぎました。ビルド、テスト、画面の確認は行っていません。
- iPad のトラックパッドで、指を離した後の慣性と端での跳ね返りに対応しました。ビルドとテストは行っていません。
- `ruvo.config.ts` の `links` に書いた[リンク](api/router.md)から、iOS、macOS、Android の同梱版の画面を開けるようにしました。ネイティブでは画面の履歴を保存し、次の起動で戻します。ビルドとテストは行っていません。
- iOS で、指の長押しによる[文字の選択とコピー](use/text-selection.md)に対応しました。ビルドとテストは行っていません。
- ステータスバー、画面の向き、自動消灯を変える [Screen](use/screen.md) を iOS につなぎました。ビルドとテストは行っていません。
- 入力欄ごとに自動入力、確定キーの表示、大文字化、自動修正を指定できる[入力欄の補助](use/input-hints.md)を追加しました。今は iOS だけが対応します。ビルドとテストは行っていません。
- 長い一覧の見えている行だけを作る [`VirtualList`](use/virtual-list.md) を追加しました。行の大きさは固定か中身に合わせるかを選べ、横向きにも並べられます。テストと画面確認は未実施です。
- 共通エンジンの入力欄に、[元に戻す操作とやり直す操作](decisions/text-editing.md)を追加しました。macOS のキーとメニューから使えます。ほかのホストへの接続はホストごとに行います。
- `.ruvo/cache/compiler` に変換結果を保存し、`dev`、`check`、`build` の次の起動で同じ入力の変換を省きます。`check` と `build` は型検査と変換を同時に進めます。
- 文字の選択を端までドラッグすると、自動でスクロールするようにしました。
- Web 以外でも [SVG の画像](use/svg.md)を表示できるようにしました。文字、マスク、フィルターなどは未対応です。ビルドとテストは行っていません。
- 共通エンジンで、[表示した文字の選択とコピー](use/text-selection.md)に対応しました。CSS の `user-select` で選べないようにできます。指での選択と各ホストのメニューへの接続は未対応です。ビルドとテストは行っていません。
- 要素を深く重ねた画面で、スタックの小さいスレッドが異常終了する問題を直しました。根から 256 段を超える要素は表示せず、警告を出します。
- 入力欄で右から左へ書く文字を右に寄せ、左右のキーで見た目の向きにキャレットが動くようにしました。Web は未対応です。
- 共通エンジンに[複数行の入力欄](decisions/text-editing.md) `textarea` を追加しました。改行、折り返し、行ごとの移動、欄の中のスクロールに対応します。macOS の改行と行の移動のキーから使えます。
- Engine が読めない CSS を、`ruvo check` や `ruvo dev` の端末にファイル名と行番号付きで表示します。
- 通信、機密情報の保存、生体認証、共有を Android のホストにつなぎました。ビルドと動作の確認は行っていません。
- [機密情報の保存](use/secure-storage.md)、[生体認証](use/biometrics.md)、[共有](use/share.md)の SDK とテスト用の代役を追加しました。iOS と macOS のホスト、Web の共有につながります。ホストのビルドと動作の確認は行っていません。
- Android、iOS シミュレーター、macOS の同梱版で、`View` と `Text` で書いた内容を[ホーム画面のウィジェット](use/widgets.md)に表示できるようにしました。押すとアプリが開きます。ビルドと表示の確認は行っていません。
- [Network.request()](use/network.md) を追加しました。https の宛先と文字列をやり取りでき、中止、時間切れ、大きさの上限に対応します。Web、iOS、macOS で使えます。iOS と macOS のビルドと動作の確認は行っていません。
- [Location.current()](api/location.md) と[いまの座標](../examples/location/src/App.tsx) を追加しました。Web と、Android・iOS・macOS の同梱版での許可確認、概算の位置の取得、中止、テスト用の代役に対応します。
- `require` と `module.exports` で書かれた [CommonJS のファイルと npm パッケージ](compiler.md)を読み込めます。文字列をそのまま書いた `require` が対象です。テストと実行は行っていません。
- CSS の `url()` が指す画像やフォントを、[import と同じ素材](compiler.md)として送るようにしました。テストと実行は行っていません。
- 文字列を指定した [`import()`](compiler.md) で同梱モジュールを遅延評価できます。`ruvo inspect --json` の `lazyModules` に対象を表示します。
- 標準の TypeScript、TSX、CSS と独自の JSX ランタイムで画面を記述できます。実行時の npm 依存はありません。
- `View`、`Text`、`Button`、`Input`、`Image` と、`state`、`computed`、`batch`、`effect`、フックと画面情報の購読を [SDK](api/README.md) に追加しました。
- [CSS](css-compatibility.md) の基本的な Flexbox、変数、擬似クラス、メディアクエリ、トランジション、キーフレームと CSS Modules に対応しました。
- `display: grid` に対応しました。`fr`、`repeat()`、`minmax()`、`auto-fill` による列と行、線の番号と `span` での配置、`dense`、揃え方を使えます。範囲は [CSS 対応表](css-compatibility.md) にあります。
- 画面を複数の指で押したとき、各要素の `:active` が最後の指を離すまで続きます。画面の中断やフォーカス喪失で残った押下を取り消します。
- 根の要素を別の要素に移し、その要素ごと削除すると、次の描画でエンジンが異常終了する問題を修正しました。
- `:where()` の引数がスタイルの優先順位を引き上げる問題を修正しました。
- ネイティブ版とヘッドレスで `text-align` の中央揃え、末尾揃え、両端揃えが文字や選択位置に反映されない問題を修正しました。
- 画面を隠したときにフォーカスを解除し、以前のボタンや入力欄にキー操作、長押しや変換中の文字が届く問題を修正しました。
- レイアウト部品の `Row`、`Column`、`ScrollView`、`SafeAreaView`、`Container`、`Spacer`、`Divider` を追加しました。
- `Modal`、`Dialog`、`Sheet`、`Drawer`、`Tabs`、`Select`、`DatePicker`、`TimePicker`、`Icon`、`Slider`、`Stack` を追加しました。ポインターのイベントに、通知先からの位置 `offsetX`、`offsetY` と大きさを加えました。
- `Slider` が複数の指の操作を取り違える問題、`Select` で選ぶとフォーカスが失われる問題と読み上げに選んだ値が伝わらない問題、CSS の変形をした要素で `offsetX`、`offsetY` がずれる問題を直しました。テストは行っていません。
- レイアウト部品の `Grid` と `List` を追加しました。テストは行っていません。
- 複数行の入力欄の `TextArea` を追加しました。
- 四角形、円、線、多角形、曲線、文字、画像を座標で置く [Canvas](use/canvas.md) を追加しました。グラデーションと破線も使えます。ビルドとテストは行っていません。
- `Checkbox`、`Radio`、`Switch`、`Progress`、`Spinner` を追加しました。`role` と `aria-*` の型と、すべての要素の `disabled` も指定できます。
- 要素に `center`、`gap`、`padding`、`size`、`weight` を直接指定できるようにしました。優先順位は [SDK の仕組み](runtime-sdk.md) にあります。
- 数値の状態を動かす `animate` と `spring` を追加しました。停止、再開、途中終了と動きの軽減に対応します。
- [Ruvo Router](api/router.md) を追加しました。履歴、タブ、全画面のモーダル、型付き引数、Web のリンクと履歴、戻る操作と復元に対応します。
- macOS でウィンドウとメニューにアプリの名前を表示するようにしました。Tab で移したフォーカスを VoiceOver に知らせ、診断の文字を選択した後にキー入力が届かなくなる問題を修正しました。
- iOS で、部品のオンとオフ、選択、開閉、割合と、内容の変化を VoiceOver に伝え、スライダーを増減できるようにしました。文字の大きさとコントラストの設定も画面に反映します（未検証）。
- iOS で `textarea` に改行を入れ、外付けキーボードの ⌘Z と ⇧⌘Z、3本指の操作で入力を取り消し、やり直せるようにしました（未検証）。
- iPad のトラックパッドとマウスで、スクロールと `:hover` を使えるようにしました。iOS で大きな画像を読み込む間に画面が止まらないようにしました（どちらも未検証）。
- macOS の支援技術に伝わる要素の位置が上下逆になる問題を修正しました。
- macOS の支援技術に、チェック、選択、開閉、量などの状態を伝えるようにしました。スライダーの増減、内容が変わったときの読み上げ、OS の「コントラストを上げる」設定にも対応します。
- macOS の入力欄で、「編集」メニューとキーから取り消しとやり直しができるようにしました。複数行の欄の改行と行の移動にも対応します。
- macOS のウィンドウの題名、大きさ、全画面を変える [Window](use/window.md) と、メニューバーにメニューを加える [MenuBar](use/menu-bar.md) を追加しました。
- macOS で、横向きに記録された写真が回転したまま表示される問題を修正しました。
- Web で読み上げ用の入力欄から編集を始めると、最初の文字を取りこぼす問題を修正しました。直接入力、選択範囲の変更、Tab 移動で同じ欄を使います。
- [読書ノート](../examples/navigation/src/App.tsx) のメモを再起動後も読めるようにしました。読み込みの再試行、失敗時の下書き保持、削除前の確認を追加しました。
- [テキストファイル](api/files.md) の作成、読み取り、一覧、上書き、削除に対応しました。アプリごとに保存し、同名への上書きは明示した場合だけ許可します。
- [設定と端末情報](api/storage.md) を追加しました。`Storage` で文字列を保存でき、`Platform`、`SystemTheme`、`Keyboard` から表示環境を取得できます。
- [コピーと触覚](api/device.md) に対応しました。押下ごとの回数制限があり、非対応・拒否・中止を区別できます。
- [通知](api/notifications.md) の許可確認、申請、即時投稿を追加しました。
- [撮影とプレビュー](api/camera.md) を追加しました。Android と iOS の撮影画面、またはブラウザの画像選択から一枚を表示できます。iOS は現在シミュレーター版だけを作れるため、OS の写真選択を開きます。
- [初期サンプル](examples/README.md) としてあいさつ、カウンター、文字入力、動きの比較、読書ノート、画面の配色、和の色見本、星を結ぶ、お茶の時間、旅の一枚を用意しました。
- `ruvo dev` のターミナルに、各端末の `console` と例外を[端末の名前付き](dev-update-flow.md)で表示するようにしました。例外には元のソースの位置と呼び出しの一覧を付け、ボタンを押したときなどの例外も開発中の画面に表示します。
- 状態を変えたとき、その値を読んだコンポーネントだけを[再評価](decisions/partial-update.md)するようにしました。描画中に状態ではない変数を読む部品は、ほかの状態の変更では更新されなくなります。
- 描画、計算値、`effect` が失敗した後、原因の状態を直すと更新が再開するようにしました。後始末や副作用の一つが失敗しても、残りを実行します。
- `computed` の結果が変わらないとき、それだけを読む `effect` を再実行しないようにしました。
- `onInput` が失敗したとき、入力欄がアプリの値に戻らない問題を修正しました。
- `useViewport()` から OS の文字サイズの倍率と高コントラストの設定を読めるようにしました。

- `<Text {...props} key="a">` のように、属性の展開より後に `key` を書いても表示できるようにしました。
- 名前のない `export default () => { … }` の中の `state` と、`state(0) as any`、`satisfies`、`!` を付けた `state` も、保存後に値を引き継ぎます。
- モジュール直下の `for await`、デコレーター、先頭の `#!` を、実行時ではなく変換時のエラーとして知らせます。`state` と同じ行にあるエラーの列のずれを直しました。
- 配布用の JavaScript から、再読み込み用のコンポーネント識別子、`state` の変数名キー、依存パッケージの `sourceMappingURL` を除きました。

- コンポーネントの中の `effect` と `computed` は、state とファイル直下の値だけを使う場合、関係のない再描画で作り直さなくなりました。属性やローカル変数を使うものは、今までどおり描画のたびに作り直します。

- 入口のファイルに画面を返す関数の default export がない場合と、クラスを default export した場合に、`ruvo check` と `ruvo build` がエラーで止まり、`ruvo dev` は端末に注意を表示します。これまでは何も表示されず空の画面になっていました。

### 開発・検証向け

- [環境別の対応状況](platform-support.md) を確認の段階ごとの表にし、[OS ごとの確認手順](os-checks.md) と Linux の画面操作の検査を追加しました。
- ファイル監視の集約を時刻で調べるテストと、OS の通知を調べるテストに分けました。macOS で通知が分かれたり遅れて届いたりしても失敗しません。
- コンパイラの全変換で、スクリプトと CSS を import の探索より前に[まとめて変換](compiler.md)します。複数のスレッドも使えますが、測定した 4 コアの環境ではスレッドの数による差はありませんでした。
- コンパイラが変換結果を[ディスクに保存](decisions/compiler-cache.md)できます。入力、エントリの指定、コンパイラが変わった結果や壊れた保存ファイルは使わずに変換し直します。
- `ruvo inspect` に [固定・動的な JSX の内訳](compiler.md) を追加しました。同じ表示を保つ末端の再利用とキー付きリストの照合を改善し、[両 JS エンジンでの測定](benchmarks.md) を追加しました。

- `ruvo` からの名前付き import を分け、数値補間を使わないサンプルから `ruvo/animation` を除きました。[機能の選択](decisions/features.md) と [容量の測定](verification.md) に条件を記載しています。
- iOS で描画面全体が入力欄として認識され、個々のボタンや文字が支援技術から見えなくなる問題を修正しました。編集中は入力先の位置と名前を公開します。
- [仮想端末の画面検査](mobile-testing.md) にカウンター、文字入力、読書ノート、配色設定、和の色見本、[星を結ぶ](../examples/touch/src/App.tsx) を追加しました。2 本指の同時操作、日本語の変換範囲と絵文字の削除も検査します。
- [配布用の機能選択](decisions/features.md) を追加しました。`ruvo inspect --json` で必要な設定、ファイル、触覚、通知、撮影を確認できます。
- [キャッシュ](setup-and-cache.md) に `--usage` と `--prune` を追加しました。種類ごとの最新を残し、古いホストの整理候補を確認できます。実行には `--apply` が必要です。
- 開発中もアプリが使う SDK のモジュールだけを変換し、保存後の追加と削除を差分で送ります。
- 画面なしの開発ホストで、一度だけのタイマーが終わった後も待ち時間が 0 のままになる問題を修正しました。
- 開発時のモジュール更新が成功したときに、以前のタイマーと購読を解除し、削除した状態を処分します。失敗した場合は直前のモジュールを再利用します。
- `create`、`init`、`dev`、`setup`、`doctor`、`devices` とホストのキャッシュを追加しました。macOS、Web、iOS シミュレーター、Android エミュレーターの同時起動に対応しました。
- 型検査、差分変換、状態を保つ更新、診断表示、修正後の復帰に対応しました。設定は [ruvo.config.ts](api/configuration.md) で指定できます。
- `check`、`lint`、`format`、`test`、`inspect`、`benchmark`、`build`、`clean`、`cache`、`version`、`upgrade` の [CLI](cli.md) を用意しました。
- 開発接続を含まない Web 一式、Apple の .app、Android APK を作成できます。Android はローカルで Rust と Java のホストを再利用し、16 KB ページの整列を検査します。

### 互換性

初版のため、以前の公開版からの移行手順はありません。0.x 系では API、開発用プロトコル、キャッシュ形式が変わることがあります。破壊的な変更はこの履歴に記録します。`ruvo upgrade` は生成した SDK 型が対象です。CLI の更新は [導入手順](getting-started/README.md) に従います。

[対応環境](platform-support.md) ・ [実測](benchmarks.md) ・ [今後の計画](roadmap.md)
