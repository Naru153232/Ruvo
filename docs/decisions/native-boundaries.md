# 031 ネイティブとの境界

Rust と、C、Swift、Java の間で受け渡すものの所有者と寿命をまとめます。境界を変えるときは、この表とテストを一緒に直します。

## 境界ごとの約束

| 境界 | 所有者 | 解放の時点 | スレッド | 終わった後や中止した後に届いたもの |
|---|---|---|---|---|
| [QuickJS](../../crates/ruvo-js-quickjs/src/lib.rs) | `QuickJsEngine` が実行環境を持つ。値は外に出さず、文字列に複製して返す | `QuickJsEngine` を破棄したとき。未完了の Promise と循環参照も解放する | 作ったスレッドだけ | 届かない。待っている処理は呼び出しの中で進める |
| [JavaScriptCore](../../crates/ruvo-js-jsc/src/lib.rs) | `JscEngine` がコンテキストを持つ。値はスタックにある間だけ使う | `Drop` で一度だけ返す | 作ったスレッドだけ | 届かない |
| [Apple の Swift](../../crates/ruvo-native-apple/src/bridge.rs) | 依頼は Rust が番号で持つ。文字列は呼び出しの間だけ有効で、両側が複製する。UI 部品は `ViewHandle` が持つ | 依頼は結果、中止、依頼元ホストの破棄で取り除く。UI 部品は `Drop` で `ViewBox.dispose()` を呼び、親から外してから解放する。ライブラリは終了まで閉じない | 開始と中止はメイン。結果は任意のスレッドから受け、メインキューに移す | 番号が登録にないので捨てる |
| [Apple のサービス](../../crates/ruvo-services-apple/src/lib.rs) | 依頼は Rust が番号で持ち、画面は弱参照で借りる | 結果か中止で取り除く | 同上。キーチェーンは専用の直列キュー | 捨てる。閉じた画面を生かし続けない。確定した保存は戻らない |
| [Android の JNI](../../crates/ruvo-shell-android/src/bridge.rs) | Java には番号だけを渡し、`Host` は UI スレッドの一覧が持つ。Java への参照は `Global` が持つ | `destroy` で一覧から取り出してから破棄する | UI スレッドだけ。通信のスレッドは Java を通して移す | 知らない番号と、別のスレッドからの呼び出しは何もしない。panic は Java の例外にする |
| [Windows と Linux の C++](../../crates/ruvo-desktop/src/native.rs) | 文字列は呼び出しの間だけ有効で、両側が複製する。結果はプロセスに一つの待ち行列が持つ | 画面のスレッドが受け取ったとき。ライブラリと C++ のスレッドは終了まで残す | 結果は任意のスレッドから受ける。Windows の UI 部品は作ったスレッドだけ | Engine が番号で捨てる |

Apple と Windows では、部品を作る関数が空のポインターを返したときは所有者を作りません。
成功時だけ `ViewHandle` に解放を任せます。iOS の[画面遷移](../../crates/ruvo-shell-ios/src/ios/transition.rs)は
完了したアニメーターと現在のものを照合し、一致したときだけ写しとアニメーターを手放します。

[iOS のタブ](../../crates/ruvo-native-apple/swift/TabBar.swift)は、ウィンドウから一時的に外れても
子コントローラーを残します。部品を破棄するときは親への通知、子のビューの取り外し、
親からの取り外しの順に行います。アプリが非アクティブで通知を保留する間も、表示するアイコンは用意します。

Apple の [Swift への依頼](../../crates/ruvo-native-apple/src/bridge/calls.rs)はホストごとに区別します。
一時的に非アクティブになっても依頼は残します。ホストを破棄したら開始前の依頼は捨て、
返答を待つ依頼はそのホストの分をすべて外してから Swift に中止を伝えます。
中止の途中で新しく始まった依頼や別の画面の依頼には触れません。既に確定した購入や保存は戻せません。

[Apple の写真](../../crates/ruvo-native-apple/swift/Photos.swift)は 1 回の選択ごとに 1 枚ずつ処理し、
次の写真を開く前に中止と合計サイズを確認します。JPEG の Base64 が合計 3,733,333 文字を
超える場合はその写真を Base64 に変える前に打ち切り、`too_large` を返します。読めない画像があれば `corrupt` を返し、
変換済みの一部だけを成功として返すことはありません。
古い選択画面からの完了や中止は、次の選択には反映しません。

[Android の PDF](../../crates/ruvo-shell-android/pages/PdfPages.java)は、ホストごとに同時に 2 件まで
取得し、文書を替えたら接続の切断を別スレッドに頼みます。開く、各ページを描く、閉じる処理は
同じ作業スレッドで順に行います。画面から外れた行は[待ち行列](../../crates/ruvo-shell-android/pages/PdfJobs.java)
から取り除きます。OS で既に描いている場合は、描画の終了後に画面へ渡さず画像を解放します。

[Web ホスト](../../crates/ruvo-shell-web/web/wasm-host.js)は Wasm の例外を受けた時点で
文字列の確保を含む呼び出しを止め、イベント購読と予約した処理を取り消します。
起動時には、非表示で開いたページも含め、最初の表示状態を Engine に渡します。

通信や値の保管など（`complete_service` で返すもの）の番号は、上位の桁が Engine ごとに違うので、前のアプリへの結果が次のアプリに届くことはありません。位置情報、撮影、通知の番号は Engine ごとに 1 から始まるので、ホストが画面ごとに渡し先を分けます。

## 確かめるテスト

| 起きること | テスト | 使うもの |
|---|---|---|
| 作成と破棄の繰り返し、未完了の処理を残した終了 | [js-quickjs の engine.rs](../../crates/ruvo-js-quickjs/tests/engine.rs) | QuickJS の C のコード |
| 作成失敗時の解放 0 回、成功時の解放 1 回 | [Apple](../../crates/ruvo-native-apple/src/bridge.rs)・[Windows](../../crates/ruvo-desktop/src/native.rs) | Rust の代役 |
| Apple のホスト破棄、二重の中止、中止中の再入と別画面の依頼 | [calls.rs](../../crates/ruvo-native-apple/src/bridge/calls.rs) | Rust と Swift の中止関数の代役 |
| Swift の部品を親から外す順序と、写真の合計サイズ、変換失敗、中止、再選択 | [Resources.swift](../../crates/ruvo-native-apple/tests/Resources.swift) | macOS の Swift と部品の代役 |
| PDF の取り消し、切断、一時ファイルの削除、行の再利用 | [PdfJobsTest.java](../../crates/ruvo-shell-android/tests/requests/PdfJobsTest.java) | JVM と接続の代役 |
| Android のホスト破棄と受信待ち | [websocket.rs](../../crates/ruvo-shell-android/tests/websocket.rs) | ローカルの接続と Java への強参照の代役 |
| Web の初期状態と停止後の入力 | [lifecycle.test.mjs](../../crates/ruvo-shell-web/tests/web/lifecycle.test.mjs) | Node.js、DOM と Wasm の代役 |
| 別スレッドからの結果、null と不正な文字列、起こし方の差し替え、同時の結果 | [desktop の native.rs](../../crates/ruvo-desktop/src/native.rs) | Rust だけ。Miri でも動く |
| 中止後と二重の結果、画面の差し替え、終了後の結果、値の表示 | [engine の secrets.rs](../../crates/ruvo-engine/tests/secrets.rs) | QuickJS と代役のホスト。Apple では JavaScriptCore も |
| モジュールの差し替えとタイマー | [engine の disposal.rs](../../crates/ruvo-engine/tests/disposal.rs) | QuickJS |

Apple の Swift と Android の JNI は、上の表をソースから読み取りました。生成と破棄を実機で繰り返すテストはまだありません。優先順は、Android の `destroy` の後に届く結果、Apple の UI 部品の解放です。

## 秘密の値

`SecureStorage` の依頼と結果の型には `Debug` を付けず、記録とエラーに値を出しません。テストの失敗表示にも値を出しません。JS に渡した文字列は、JS のエンジンと OS がメモリに複製するので、使った後に完全に消えることは保証できません。

検査の実行方法と結果は[検証結果](../verification.md#miri-と-sanitizer)にあります。
