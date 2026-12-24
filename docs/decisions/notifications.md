# 009 ローカル通知の許可と投稿

## 課題と選択肢

初回起動だけで通知を求めると、利用者は目的を確かめる前に判断することになります。同じ端末の操作を複数の画面が待つと、閉じた画面の結果が別の画面を更新するおそれもあります。端末機能を一つの名前空間に集める方法は便利ですが、既存アプリの再ビルド時に新しい権限の宣言が加わる問題があります。

## 採用した方法

1. [公開 SDK](../../packages/velix/src/notifications.ts) を `velix/notifications` から読み込みます。テスト用の代役と型は別モジュールです。実際の配布コードに実装が残った場合だけ、CLI が対応ホスト用の機能を有効にします。Android のマニフェストと Java のソース選択、Rust の機能とキャッシュキーは同じ判定を参照します。
2. 照会、許可の要求、即時投稿を分けます。ネイティブでは [Engine](../../crates/velix-engine/src/notifications.rs) でも引数と操作元を調べます。SDK を通らない呼び出しでも、起動時の申請や一操作での二重投稿はできません。Web はブラウザの操作と許可に従います。
3. ネイティブでは一度に一件だけ保留します。OS 用には単調に増加する番号を割り当てます。中止時には所有者を解放し、遅れて届いた結果と別の番号の応答を捨てます。画面終了時の中止はアプリが `useEffect` の後処理で行えます。
4. [Apple の処理](../../crates/velix-notifications-apple/src/lib.rs) は設定から必要な値だけを読み、メインキューで所有者とビューの弱参照を確認します。[前面への表示](https://developer.apple.com/documentation/usernotifications/handling-notifications-and-notification-related-actions) 用の代理を保持し、[投稿時](https://developer.apple.com/documentation/usernotifications/scheduling-a-notification-locally-from-your-app) に音や繰り返しを指定しません。iOS は画面が前面に出てから最初の状態を照会します。iOS シミュレーターの初回起動で設定の応答が返ってこない事例があり、2 秒後に状態の照会だけを一度再試行します。先着した一件にだけ応答し、8 秒以内に応答がなければ `io` を返します。利用者の回答には期限を設けません。
5. [Android の処理](../../crates/velix-shell-android/notifications/LocalNotifications.java) は UI スレッドで次のイベントまで実行を待ちます。許可画面の回答を保留中にアプリが中止しても、ほかの依頼へその回答を転送しません。投稿の直前に通知チャンネルを確認します。

## 予約と押下の受け取り

予約は OS に任せます。Apple は通知センターの時刻トリガー、Android は `AlarmManager` の不正確なアラームを使い、正確な時刻の権限は求めません。Android は予約の一覧を持てないため、内容をアプリ専用の設定に保存し、再起動の後に予約し直します。

押下は、Engine が `notification` と `link` のイベントに分けて渡します。開いてよい画面の判定はリンク起動と同じく `Router` が行います。Android の受け口はほかのアプリからも呼べるので、通知の内容を命令として扱いません。

## 制約と見直す条件

通知の受付と実際の表示には時間差があります。OS が受け取った後の取り消しや表示の保証は提供しません。複数種類の権限を扱う場合は操作名ごとの検査と、各 OS で申告が必要な用途の記述を見直します。プッシュ通知を追加する場合は端末外への情報の送信と失効を別途設計します。

[利用方法](../api/notifications.md) ・ [機能選択の試験](../../crates/velix-compiler/tests/features.rs) ・ [中止と遅延応答の試験](../../crates/velix-engine/tests/notifications.rs)
