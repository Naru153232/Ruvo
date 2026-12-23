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

1. [SDK](../../packages/velix/src/widgets.ts) がアプリの実行中に部品を呼び出し、要素を作る命令の列にします。画面の状態には触れません。
2. [Engine](../../crates/velix-engine/src/widgets.rs) が画面とは別の木を作り、同じ CSS を明るい配色と暗い配色で一度ずつ計算します。`vw` などの基準は 160 × 160 の仮の画面です。
3. ホストは結果を保存し、OS に描き直しを頼みます。アプリが終了しても保存した内容が残ります。

`view` と `text` 以外の要素は、黙って消さずに `invalid` で断ります。移せない CSS は名前をログに出します。中身の更新は、アプリが動いている間に限ります。時間ごとの自動更新は、背面で JS を動かす仕組みが別に必要なため含めません。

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

[配置ファイル](../../crates/velix-android-package/src/widgets.rs)は、部品が 1 つだけのものを向きと揃え方の組み合わせごとに作り、[RemoteViews](../../crates/velix-shell-android/widgets/WidgetViews.java) の入れ子で木を組み立てます。Gradle と AndroidX は加えません。

種類は OS がクラスで見分けます。アプリごとに Java を変換し直さないよう、8 個の受け口を先に変換し、マニフェストで使う分だけを登録します。番号は設定の並び順なので、公開後の並べ替えには対応しません。`velix/widgets` を使わないアプリには、Java も配置ファイルも入りません。共用の開発用アプリにも含めません。

### iOS と macOS（提案）

WidgetKit の表示は SwiftUI でしか書けず、objc2 だけでは作れません。初期仕様の第 5 章は OS の API のための Swift を認めているので、ウィジェットの拡張機能に限って使います。

- Swift は、JSON を読む処理と SwiftUI への変換だけにします。計算は Engine に残し、iOS と macOS で同じファイルを使います。
- Xcode のプロジェクトは加えません。`xcrun swiftc` で変換し、CLI が `.appex` を組み立てて署名します。ウィジェットを使わないアプリは Swift を必要としません。
- アプリから `WidgetCenter` を呼ぶ部分も Swift です。C の関数を 1 つ公開し、ホストの Rust から呼びます。
- iOS では App Group でデータを渡します。実機では開発者アカウントの設定が必要で、シミュレーターのローカル署名で足りるかは未確認です。
- macOS の拡張機能はサンドボックスが必須です。ローカル署名では App Group を使えない可能性があるため、サンドボックスのないホストが拡張機能のコンテナへ書く方法を候補にします。

### Windows（提案）

表示データを Adaptive Cards の JSON に移せば、同じ SDK で対応できます。MSIX と署名、Windows App SDK への依存が増え、動かせる環境もないため、実装は Windows ホストのパッケージ化の後に行います。

## 制約と見直す条件

- 使える CSS は一部だけです。[使い方](../use/widgets.md)に一覧があります。
- ボタンごとの処理、画像、設定画面には対応しません。必要になったら、押した場所をアプリのリンクとして渡す方法から検討します。
- アプリの終了中に更新する要望が出たら、値の予定表を先に送る形式を検討します。WidgetKit の timeline と相性がよく、JS を動かさずに済みます。
- ソース上で確認した段階です。APK のビルド、各 Android 版での表示、暗い配色、文字サイズの変更は未検証です。
