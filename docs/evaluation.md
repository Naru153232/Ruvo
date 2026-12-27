# 実装済みの部品と機能の評価

2026 年 12 月 24 日（日本時間）の main（`3d99f10`）のソースと文書を読んだ評価です。セキュリティは別に検証するため、含みません。

**この評価ではビルド、テスト、画面の確認をしていません。** 判定はソースから分かる完成度と設計についてのもので、動作の保証ではありません。性能の数値は [ベンチマーク](benchmarks.md) の過去の測定を引用しています。

| 判定 | 意味 |
|---|---|
| 良い | 必要な機能がそろい、大きな設計の問題は見つからない |
| 要改善 | 使えるが、一般的なアプリで困る不足や問題がある |
| 未実装 | 機能がない |

## 結論

- 状態管理、レイアウト、フォーム、Router、端末機能の窓口はよくできています。React を知っている人なら、ほぼ同じ書き方で小さなアプリを作れます。
- 一方で、一般的なアプリに必要な土台が 3 つ欠けています。サーバーの画像の表示（Web 以外）、要素への参照によるフォーカスとスクロールの操作、逐次の通信です。
- 部品の数より、動作の確認と細部の仕上げが遅れています。後から加えた機能の多くは、文書に「ビルドと動作は未確認」と書かれたままです。新しい機能を足す前に、次の優先順位の上から片付けることを勧めます。

## 改善の優先順位

2026-12-24 の追記: 2（https の画像の表示とキャッシュ。`onLoad` などは未対応）、3（`ref` の `focus`、`blur`、`scrollTo`、`scrollToEnd`。`scrollToIndex` と大きさの取得は未対応）、4（フォーカスと読み上げの閉じ込め。`dialog` の役割は未対応）、5（同じ参照の関数と `memo`）、8 のうち通信、ファイル選択、通知に対応しました。下の表と判定は対応前のものです。どれもビルドと動作は未確認です。

2026-12-25 の追記: 入力欄の `autoFocus`、`readOnly`、`maxLength`、`useSyncExternalStore`、`useImperativeHandle`、`createResource` の `remove`、`VirtualList` の `onEndReached` と `empty`、`Icon` の `aria-label`、Linux と Windows を含む `ruvo doctor` に対応し、文書の食い違いの一部を直しました。画面と実機では未確認です。

### 優先度 1: 一般的なアプリを作る前に必要

| # | 改善すること | 根拠と理由 |
|---|---|---|
| 1 | 今ある機能を各 OS でビルドして動かす | 確認済みなのは 0.1.0 の初期版の範囲だけ。Windows は一度もビルドしておらず、Linux は画面の動作が未確認。ほかの改善の成否もこれがないと判断できない |
| 2 | `Image` で https の画像を表示し、`onLoad`、`onError`、代わりの画像を足す | iOS、macOS、Android、Windows、Linux の `load_image` は必ず失敗を返す（例: [iOS](../crates/ruvo-shell-ios/src/ios/platform.rs)）。`Network` の応答も文字列だけなので、アプリ側で補えない。一覧、プロフィール、商品の画面が作れない |
| 3 | 要素への参照（`ref`）と、`focus()`、`blur()`、`scrollTo()`、`scrollToIndex()`、大きさの取得 | [SDK](../packages/ruvo/src/jsx-runtime.ts) に命令で操作する手段がない。検証に失敗した欄への移動、チャットの末尾への移動、`autoFocus` ができない |
| 4 | 重ねる部品の中にフォーカスを閉じ込め、後ろを読み上げから外す | [Modal などの制限](use/overlays.md)に記載済み。[Tab の移動](../crates/ruvo-engine/src/input/keyboard.rs)は画面全体を回る。`dialog` の役割もない。支援技術とキーボードの利用者が迷う |
| 5 | 関数を渡した子の不要な再評価をなくす | [`sameProps`](../packages/ruvo/src/core/render.ts) は、関数があれば参照が同じでも評価し直す。`useCallback` で固定しても効かず、`memo` は比較関数を無視して[部品をそのまま返す](../packages/ruvo/src/react.ts)。`onPress` を持つ行の一覧で、親の更新が全行に広がる |

### 優先度 2: 実用の品質に必要

| # | 改善すること | 根拠と理由 |
|---|---|---|
| 6 | 部分再描画を検証して有効にし、その後 GPU 描画に進む | Web 以外は毎回画面全体を CPU で描く。[部分再描画](decisions/redraw.md)は実装済みだが無効。影のある長い一覧は、Linux の仮想マシンでの測定で中央値 15.11 ms、p95 21.39 ms で、60 Hz の 16.67 ms を超えることがある |
| 7 | macOS、Android、Windows、Linux の画像の展開を別スレッドにする | iOS は別スレッドで展開するが、ほかは `load_image_data` の中で展開が終わるまで待つ。大きな写真で操作が止まる恐れがある |
| 8 | Linux と Windows に通信、ファイル選択、機密情報の保存、通知を足す | 共通の[デスクトップのホスト](../crates/ruvo-desktop/src/platform.rs)は、これらをすべて「使えない」と返す。通信がないので、サーバーを使うアプリが動かない |
| 9 | WebSocket、バイナリの受信、逐次の受信 | [Network の制限](use/network.md)に記載済み。チャット、配信、ファイルのダウンロードに必要 |
| 10 | `VirtualList` に、末尾に近づいた通知、見出し、区切り、空の表示を足す | React Native の `FlatList` と `SectionList` にある、追加読み込みの手段がない |
| 11 | `Select` を重ねて表示し、外側を押す、Escape、矢印キーに対応する | 今は[一覧がその場で開き](../packages/ruvo/src/components/picker.ts)、下の内容を押し下げる。閉じるには選ぶか、もう一度見出しを押す |
| 12 | `Suspense` が待つ間も子の state を保ち、`createResource` の保存に上限か削除を付ける | [Suspense](use/suspense.md) は表示中の子が待ち始めると state を失う。[`createResource`](../packages/ruvo/src/core/suspense.ts) は key ごとの結果を消す手段がなく、検索語などを key にするとメモリが増え続ける |

### 優先度 3: 使いやすさと一貫性

| # | 改善すること | 根拠と理由 |
|---|---|---|
| 13 | 部品の props の名前と型をそろえる | 下の「API の一貫性」を参照 |
| 14 | 重ねる部品の閉じる動き、Router の戻る動きと指に追従する戻り | 開閉の動きがなく、Router の `animation` は表示する側だけ。iOS の操作感との差が大きい |
| 15 | 連絡先、カレンダー、写真、センサー、課金、プッシュ通知の Android 対応 | [iOS だけの機能](use/native.md)が多く、「1 つのソース」の利点が薄れる |
| 16 | 開発版で iOS 固有の機能を使えるようにする | `ruvo dev ios` には機能のライブラリが入らず、毎回 `ruvo build ios` が必要 |
| 17 | CSS の `background-image: url()`、`text-shadow`、`text-transform`、行数の制限、擬似要素 | [CSS 対応表](css-compatibility.md)の未対応のうち、見た目の再現でよく使うもの |
| 18 | 文書の食い違いを直す | 下の「文書」を参照 |

## 部品

| 部品 | 判定 | 良い点 | 不足と問題 |
|---|---|---|---|
| View、Text、Button | 良い | イベント、役割、簡略化した属性がそろう | 深さ 256 段を超える要素は表示しない |
| Input、TextArea | 要改善 | 自動入力、確定キー、日本語変換、元に戻す操作 | `autoFocus`、最大文字数、読み取り専用がない。確定は `onKeyDown` で Enter を調べる。入力の補助は Linux、macOS、Windows では無視する |
| Image | 要改善 | import した画像を型付きで扱える | https の画像は Web だけ。読み込みの通知がない |
| Icon、`<svg>`、npm のアイコン集 | 良い | `lucide-react` などをそのまま使える | Web 以外では SVG の文字とフィルターなどを省く |
| Row、Column、Stack、Grid、Container、Spacer、Divider | 良い | CSS と組み合わせやすい | なし |
| SafeAreaView | 良い | キーボードと回転に自動で追従する | なし |
| ScrollView | 要改善 | 慣性、跳ね返り、キー操作 | 位置を指定して動かせない。スクロールバーをつかめない。慣性は OS の標準と一致しない |
| List | 要改善 | 書き方が簡単 | 全行を作る。React Native の利用者は `FlatList` と同じものと誤解しやすい |
| VirtualList | 要改善 | 行の大きさの自動計測、横向き、基準の行の維持 | 優先度 10。スクロール位置の指定もない |
| RefreshView | 要改善 | 更新中の二重の依頼を防ぐ | Web と「動きを減らす」設定では引く操作が届かない |
| Checkbox、Switch | 良い | 読み上げの状態、`onChange` に次の値 | なし |
| Radio | 要改善 | 選択中の再押下を無視する | まとめる部品がない。矢印キーで移れない |
| Slider | 良い | 複数の指の区別、キー、支援技術 | 操作の終わりの通知と縦向きがない |
| Progress、Spinner、Skeleton | 良い | 役割と既定の見た目がそろう | なし |
| Select | 要改善 | 選択後にフォーカスを戻す | 優先度 11 |
| DatePicker、TimePicker | 要改善 | 月末の日を自動で直す | OS の選択画面を使わない。年だけ選ぶと残りを 1 月 1 日として通知する。年の候補は初期値で 111 件 |
| Tabs | 要改善 | 役割と選択の状態を伝える | 矢印キーで移れない |
| BottomTabs | 良い | Router との連携、バッジ、OS ごとの見た目 | `tablist` の役割は Engine にも型にもなく、無視される |
| Modal、Dialog、Sheet、Drawer | 要改善 | 戻る操作と Escape に対応し、親の切り抜きの影響を受けない | 優先度 4 と 14。Sheet は指で下げて閉じられない |
| ContextMenu | 要改善 | 端に合わせて開く向きを変える | 矢印キーで移れない |
| FeedbackHost（toast、alert、confirm） | 良い | 関数で呼べて、結果を `await` できる | 置き忘れると確認の Promise が終わらない。警告があるとよい |
| Canvas | 良い | 図形、文字、グラデーション、画像 | 図形ごとのイベントがない |
| Video | 要改善 | 同梱と https の両方に対応 | Linux と Windows は不可。`controls` は Web だけ。上に要素を重ねられない |
| ErrorBoundary、Suspense、lazy | 要改善 | 関数だけで使え、失敗後のやり直しもある | 優先度 12 |
| 地図、WebView | 一部 |  | iOS と macOS の [地図](use/map.md) と [WebView](use/web-view.md)。WebView は Web でも使える。実機では未確認 |
| QR コードの読み取り | 未実装 |  |  |

## 状態とフック

| 機能 | 判定 | 評価 |
|---|---|---|
| `state`、`computed`、`effect`、`batch` | 良い | 読んだ部品だけを更新する。`computed` の結果が同じなら再評価を省く。`.value` の書き忘れは型検査で多くが見つかる |
| `useState`、`useEffect`、`useRef`、`useMemo`、`useReducer`、`useContext` | 良い | React と同じ形。依存配列を省いた `useEffect` は、React と違って読んだ値を自動で追跡する。この違いは移行者に目立つ形で伝えたい |
| `useCallback`、`memo` | 要改善 | 優先度 5。書けるが、再評価を減らす効果がない |
| `useLayoutEffect` | 要改善 | [`useEffect` の別名](../packages/ruvo/src/react.ts)。npm の部品が表示前の実行を前提にすると結果が変わる |
| `useImperativeHandle`、`useSyncExternalStore`、`useTransition` | 未実装 | npm の状態管理のライブラリは `useSyncExternalStore` を使うものが多い |
| `useResource`、`createResource` | 要改善 | 古い応答を捨て、読み直し中も前の値を残す。再試行、有効期限、削除がない |
| `persisted` | 良い | 保存の順序と、読み込み前の書き込みを守る。形が変わったときの移行の手段はない |
| `createForm` | 要改善 | 検証、送信中、二重送信の防止がそろう。項目を部品につなぐ補助がなく、`value` と `onChange` を毎回書く。サーバーから届いた項目別のエラーを入れられない |
| `createI18n`、`createTheme` | 良い | 複数形、書く向き、通貨に対応。Android、Linux、Windows は `Intl` がなく、日付と数値は簡易な規則になる |
| `animate`、`spring` | 良い | 1 フレームの予約にまとめ、背面で止まり、動きの軽減に従う |

## Router

判定は**要改善**です。引数の型付け、タブごとの履歴、復元、OS のリンク、Web の URL は、React Navigation の基本機能に並びます。不足は次のとおりです。

- 入れ子の画面と共通の枠（レイアウト）を宣言できません。`Router` は同時に一つだけです。
- 題名と戻るボタンを持つヘッダーの部品がありません。
- 非表示の画面を最大 128 まで保持します。`active` で止めないと、タイマーと購読が動き続けます。
- 渡せる値は文字列だけです。`https` のリンク（Universal Links と App Links）は未対応です。

## 端末機能と OS ごとの対応

判定は実装の有無です。○は実装あり、△は一部または条件付き、×は未実装です。**○も動作の確認済みという意味ではありません。**

| 機能 | iOS | Android | macOS | Windows | Linux | Web | 判定 |
|---|---|---|---|---|---|---|---|
| 設定の保存、データベース | ○ | ○ | ○ | ○ | ○ | ○ | 良い |
| URL を開く、文字のコピー | ○ | ○ | ○ | ○ | ○ | ○ | 良い |
| 通信 | ○ | ○ | ○ | × | × | △ CORS | 要改善 |
| ファイル選択 | ○ | ○ | ○ | × | × | ○ | 要改善 |
| 共有 | ○ | ○ | ○ | × | × | △ | 要改善 |
| 機密情報、生体認証 | ○ | ○ | ○ | × | × | × | 要改善 |
| ローカル通知 | ○ | ○ | ○ | × | × | △ | 要改善 |
| 音声、動画 | ○ | ○ | ○ | × | × | ○ | 要改善 |
| 位置（一度だけ、おおよそ） | ○ | △ API 30 以降 | △ 同梱版 | × | × | ○ | 要改善 |
| カメラ（写真 1 枚） | ○ | ○ | △ 同梱版 | × | × | △ 画像の選択 | 要改善 |
| 触覚 | ○ | ○ | △ | × | × | △ | 良い |
| 画面の向き、自動消灯 | ○ | ○ | × | × | × | △ | 良い |
| ウィンドウ、メニュー | － | － | ○ | × | × | － | 要改善 |
| ホーム画面のウィジェット | ○ | ○ | ○ | × | × | － | 良い |
| バックグラウンド処理 | ○ | × | ○ | ○ | ○ | × | 要改善 |
| 連絡先、カレンダー、写真、センサー、課金、プッシュ | ○ | × | × | × | × | × | 要改善 |
| 通知領域、ジャンプリストなど | － | － | － | ○ | － | － | 良い |
| 自作のネイティブコード | ○ | ○ | ○ | ○ | ○ | × | 良い |
| 継続した位置、録音、録画、Bluetooth、NFC | × | × | × | × | × | × | 未実装 |

共通の窓口の設計は良いです。中止できる `DeviceTask`、同じ形の `DeviceError.code`、`isAvailable()`、必要な機能だけの同梱、権限の自動設定がそろっています。

## CSS と描画

| 項目 | 判定 | 評価 |
|---|---|---|
| Flexbox、Grid、変数、`@media`、`@container`、アニメーション | 良い | 範囲が広く、読めない CSS をファイル名と行番号で警告する |
| 端末ごとの CSS | 良い | `@media (platform: ios)` と `App.ios.css` で分けられる |
| 見た目の表現 | 要改善 | `filter` と `backdrop-filter` は Web だけが描く。優先度 17 の不足がある |
| 描画の速さ | 要改善 | 優先度 6 と 7 |

## 性能とメモリ

数値は[ベンチマーク](benchmarks.md)と[性能目標](performance.md)の測定です。測定後に加えた機能の影響は含みません。

| 項目 | 測定値 | 目標 | 判定 |
|---|---|---|---|
| 保存から表示（CSS / TSX、中央値） | 32〜43 ms / 44〜60 ms | 50 / 100 ms 以下 | 良い |
| 容量（カウンター、size） | Web 0.8 MB、iOS と macOS 約 2.5 MB、Android 4.6 MB | 5 MB 以下 | 良い |
| 末尾の部品だけの更新（QuickJS、1,000 行、JS の処理だけ） | 0.516 ms | なし | 良い |
| 起動（Android の仮想端末、中央値） | 377.5 ms | 300 ms 以下 | 要改善 |
| 待機中のメモリ | macOS 約 51 MB、Android 約 45 MB | 30 MB 以下 | 要改善 |
| 影のある長い一覧の描画（p95、Linux の仮想マシン） | 21.39 ms | 16.67 ms（60 Hz） | 要改善 |
| 実機のフレーム落ち、電池、長時間のメモリ | 未測定 | 60 / 120 FPS | 要改善 |

## API の一貫性

全体の判定は**要改善**です。公開前の今なら、利用者への影響なしに名前と型を変えられます。

| 食い違い | 提案 |
|---|---|
| `onChange` は Input と TextArea だけ `event` を渡し、ほかは値を渡す | 今の形を保つなら、違いを型の説明に書く。そろえるなら値を渡し、`event` は 2 番目の引数にする |
| 選択肢は `Select` が `options`、`Tabs` と `BottomTabs` が `items` | どれも `items` にする |
| `Progress` の `max` は 1、`Slider` は 100 が初期値 | どちらかにそろえる |
| 読み上げる名前は `Icon` だけ `label`、ほかは `aria-label` | `Icon` も `aria-label` を受け取る |
| 対応の確認は `X.isAvailable()` だが、動画は `isVideoAvailable()` | 機能のオブジェクトにそろえる |
| `Tabs` は `ruvo`、`BottomTabs` は `ruvo/bottom-tabs` から読む | `ruvo` からも読めるようにする |
| `state` と `createForm` は部品の中ではフックだが、名前が `use` で始まらない | 名前は保ち、`ruvo check` で条件の中の呼び出しを警告する |
| `package.json` の `exports` に `*-mock`、`*-data`、`operation` などの内部のモジュールがある | テスト用の代役は `ruvo/testing` にまとめ、残りは公開しない |

## CLI と開発体験

| 項目 | 判定 | 評価 |
|---|---|---|
| `create`、`dev`、`check` | 良い | 型と CSS の誤りを位置付きで示す。保存しても state を保つ。複数の端末へ同時に送る |
| `test`、`inspect`、`--json` | 良い | 画面を開かずに押下と表示を調べられ、自動化しやすい |
| `doctor` | 要改善 | 引数なしの診断は macOS、iOS、Android、Web だけで、Linux と Windows を含まない |
| `build --release` | 要改善 | AAB と IPA を作る処理はあるが、実際の鍵と実機で試していない。Android は arm64 だけ |
| 導入 | 要改善 | npm に公開していないため `bun create ruvo` は使えない。Ruvo のソースと Rust が必要で、最初のビルドに時間がかかる |
| 部品の検査ツール、エディターの拡張 | 未実装 | 木、state、再評価の回数を見る手段がない。優先度 5 の問題にも気付きにくい |

## 文書

機能ごとの説明と [AI 向けの早見表](ai-guide.md) は良いです。ただし、実装に追いついていない記述があります。

- [環境別の対応状況](platform-support.md)は、AAB と IPA を未対応、機密情報と生体認証を iOS と macOS だけとしています。[リリースの手順](use/release.md)と Android の実装に合いません。
- 同じ文書は Linux を「一度もビルドしていない」としていますが、[変更履歴](changelog.md)には Linux でビルドした容量の測定があります。
- [CSS 対応表](css-compatibility.md)は、`inline*`、`filter`、`url()` を「部分対応」と「未対応」の両方に載せています。
- [スタイル](use/styles.md)は `position: sticky` を未対応としていますが、対応表では対応済みです。
- [Image](use/image.md) は SVG を Web だけとし、https の画像を表示できないことを書いていません。
- [iOS 固有の機能](use/native.md)は、配布用の署名を未対応としています。

## 評価の範囲

SDK の部品、フックと Router、各ホストの対応の宣言、CLI の文書を読みました。Engine と各ホストの内部は、上の指摘を確かめるために必要な部分だけを読んでいます。既存のテストが今の main で通るかは確かめていません。
