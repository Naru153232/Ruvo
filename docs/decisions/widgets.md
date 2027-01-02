# 024 ホーム画面のウィジェット

## 背景と課題

ホーム画面、ロック画面、デスクトップのウィジェットを、アプリと同じ TSX と CSS で書けるようにします。どの OS も、ウィジェットを描くのはアプリではなく OS の別プロセスです。Engine の描画結果も JS の実行環境も、そこへは持ち込めません。

| OS | 描く部品 | 更新の制約 |
|---|---|---|
| Android | [RemoteViews](https://developer.android.com/develop/ui/views/appwidgets/advanced) が許す部品だけ。入れ子は 10 段まで | OS が定期的に呼ぶ間隔は 30 分以上。アプリからはいつでも送れる |
| iOS、macOS | [WidgetKit](https://developer.apple.com/documentation/widgetkit/keeping-a-widget-up-to-date) の SwiftUI の View だけ。拡張機能は常には動かない | よく見られるもので 1 日 40 〜 70 回が目安。アプリが前面にある間の更新は数えない |
| Windows 11 | [ウィジェットボード](https://learn.microsoft.com/windows/apps/develop/widgets/implement-widget-provider-win32)の Adaptive Cards の JSON | MSIX のパッケージと Windows App SDK、COM サーバーが必要 |

## 検討した方法

- **ウィジェットの中で JS を動かす**: Android の受信処理は約 10 秒、WidgetKit の拡張機能も短時間で終わり、メモリも限られます。起動のたびに Engine と JS を読み込む設計は成り立ちません。
- **Engine で描いた画像を送る**: 見た目はそろいますが、読み上げ、文字サイズの設定、明暗の切り替え、大きさの変更に追従しません。
- **OS ごとに専用の部品を用意する**: 制約に合わせやすい一方、一つのソースから作る方針に反します。
- **計算済みの要素の木を送る**: 使える指定は減りますが、OS の部品で描くため上の問題がありません。

## 決定

計算済みの要素の木を送ります。

1. [SDK](../../packages/ruvo/src/device/widgets.ts) がアプリの実行中に部品を呼び出し、要素を作る命令の列にします。画面の状態には触れません。`registerWidget()` の部品は、画面の木とは別に state と effect を持ったまま動き続けます。読んだ state が変わると木全体を評価し直し、結果が前と違うウィジェットだけを送ります。要素は 64 個までなので、部品ごとの差分は取りません。
2. [Engine](../../crates/ruvo-engine/src/widgets.rs) が画面とは別の木を作り、同じ CSS を明るい配色と暗い配色で一度ずつ計算します。`vw` などの基準は 160 × 160 の仮の画面です。
3. ホストは結果を保存し、OS に描き直しを頼みます。アプリが終了しても保存した内容が残ります。

`view` と `text` 以外の要素は、黙って消さずに `invalid` で断ります。移せない CSS は名前をログに出します。中身の更新は、アプリが動いている間に限ります。時間ごとの自動更新は、背面で JS を動かす仕組みが別に必要なため含めません。

### 更新の速さ

- SDK は、変わったウィジェットを前の結果を待たずにまとめて送ります。一つずつ待つと、Engine が一度に受け取る回数の 16 回を超えた分が、次の操作やタイマーまで残っていました。
- Android は、ファイルへの書き込みを待たずに OS へ表示を渡します。
- iOS と macOS は、描き直しをその場で頼み、アプリを離れる直前にも頼み直します。WidgetKit は断った依頼を知らせません。[前面での依頼は 1 日の回数に数えられません](https://developer.apple.com/documentation/widgetkit/keeping-a-widget-up-to-date)が、いつ描き直すかは OS が決めます。

### 種類の定義

OS は種類の一覧を、アプリを入れるときにマニフェストや拡張機能から読みます。実行中に増やす手段がないため、[コンパイラ](../../crates/ruvo-compiler/src/widgets.rs)がソースの `<WidgetElement>` から `name`、`kind`、`title`、`size` を集め、CLI が登録します。値を固定の文字列に限るのはこのためです。

登録は `render()` の隣で行います。最初は画面の中に書く `<Widget>` にしていましたが、ウィジェットは画面の一部ではなく、置いた画面を閉じると更新が止まるため、登録の関数に替えました。渡す部品は 1 つで、そこから `<WidgetElement>` を並べて返します。種類ごとに登録する形と違い、複数のウィジェットが同じ state と effect を共有できます。

WidgetKit では `kind` ごとに 1 つの `StaticConfiguration` を作り、`context.family` でデータ名を選びます。本体は保存後にデータ名を `kind` に変換して更新を依頼します。省略時はデータ名をそのまま使います。

設定ファイルの `widgets` は、`Widgets.update()` だけを使う場合のために残します。

### 表示データ

`{"version": 1, "root": 要素}` の JSON です。64 要素、8 段、64 KiB までとします。

| キー | 値 |
|---|---|
| `type` | `row`、`column`、`text` |
| `cross` | 親と交差する向きの揃え方。`start`、`center`、`end`、`stretch` |
| `grow` | 残りの幅か高さを分け合うなら `true` |
| `width`、`height`、`radius`、`gap` | 論理ピクセル |
| `padding` | 上、右、下、左 |
| `background`、`color` | 明るい配色、暗い配色の順の `#AARRGGBB` |
| `label` | 読み上げる名前 |
| `justify`、`children` | 並べる向きの揃え方（`start`、`center`、`end`、`between`）と子 |
| `text`、`size`、`bold`、`align`、`lines` | 文字と書式 |

### Android

[配置ファイル](../../crates/ruvo-android-package/src/widgets.rs)は、部品が 1 つだけのものを向きと揃え方の組み合わせごとに作り、[RemoteViews](../../crates/ruvo-shell-android/widgets/WidgetViews.java) の入れ子で木を組み立てます。Gradle と AndroidX は加えません。

種類は OS がクラスで見分けます。処理を持つ共通のクラスはホストと一緒に変換し、[種類ごとの中身のない子クラス](../../crates/ruvo-android-package/src/widget_classes.rs)だけをアプリごとに別の dex にします。初めは 8 個の受け口を先に変換していましたが、個数に上限があり、番号が並び順で変わるため、名前から作るクラスに替えました。変換結果は名前が同じ間は使い回します。`ruvo/widgets` を使わないアプリには、Java も配置ファイルも入りません。共用の開発用アプリにも含めません。

### iOS と macOS

WidgetKit の表示は SwiftUI でしか書けず、objc2 だけでは作れません。初期仕様の第 5 章は OS の API のための Swift を認めているので、ウィジェットに限って使います。

- [表示側の Swift](../../crates/ruvo-widgets-apple/swift/WidgetViews.swift) は、JSON を読む処理と SwiftUI への変換だけにします。計算は Engine に残し、iOS と macOS で同じファイルを使います。並べ方は `HStack` ではなく独自の `Layout` で、子ごとの揃え方と残りの分け合いを CSS に合わせます。
- Xcode のプロジェクトは加えません。CLI が `xcrun swiftc` で変換し、[`.appex` を組み立てて署名](../../crates/ruvo-cli/src/platform/apple_widgets.rs)します。ウィジェットを使わないアプリは Swift を必要としません。
- SwiftUI の `WidgetBundle` は 1 つの一覧に 10 個までしか書けないため、CLI が 10 個ずつの一覧に分け、入れ子にします。
- `WidgetCenter` を呼ぶ 1 つの関数は、別の小さなライブラリにしてアプリの `Frameworks` に入れます。ホストの Rust が実行中に開くので、ホストのビルドに Swift は要りません。
- 対応は iOS 16 と macOS 13 以降です。それより古い OS では `Widgets.isAvailable()` が `false` になります。
- App Group は、ローカル署名で使えるかが分からないため使いません。iOS のシミュレーターでは端末ごとの共有フォルダー、macOS ではユーザーの `Library/Application Support/dev.ruvo.widgets/<appId>` を使います。macOS の拡張機能はサンドボックスが必須なので、このフォルダーの読み取りだけを署名の設定で許します。
- iOS の実機には App Group と開発者アカウントの設定が必要です。実機の配布そのものが未対応なので、まだ含めていません。

### Windows（提案）

表示データを Adaptive Cards の JSON に移せば、同じ SDK で対応できます。MSIX と署名、Windows App SDK への依存が増え、動かせる環境もないため、実装は Windows ホストのパッケージ化の後に行います。

### 開発版

開発用のアプリは全プロジェクトで共用するため、ウィジェットの拡張機能は入っていません。iOS シミュレーターでは、ウィジェットを持つプロジェクトだけ、共用のアプリを複製して拡張機能を足します（ネイティブコードを持つアプリと同じ方法）。ホストは常にウィジェット機能を含み、Info.plist に名前の一覧がなければ使えないと答えます。Android と macOS の開発版は未対応です。

## 制約と見直す条件

- 使える CSS は一部だけです。[使い方](../use/widgets.md)に一覧があります。
- 画像と設定画面には対応しません。
- 日時ごとの中身は、`timeline` (日時と要素の組) を表示データに足して先に送ります。`root` は予定を読まない Android 向けの今の中身です。
- ボタンは `LiveActivityIntent` にして、アプリのプロセスで実行します。出来事はアプリの UserDefaults に残すので App Group が要りません。App Intent の一覧は、`swiftc` の定数の書き出しと `appintentsmetadataprocessor` で作ります。
- ソース上で確認した段階です。APK と `.appex` のビルド、各 OS での表示、暗い配色、文字サイズの変更は未検証です。macOS のウィジェットは、アプリを `/Applications` に置かないと一覧に出ないことがあります。
