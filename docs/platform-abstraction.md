# ホストと共通エンジンの接続

[velix-platform](../crates/velix-platform/src/lib.rs) が共通の契約を定義します。OS のイベントループ、スレッド制約、ウィンドウと入力機器の API は各ホストで処理します。

| 契約 | ホストの役割 |
|---|---|
| `Platform` | 時刻、再描画、タイマー、IME、クリップボード、画像やログの要求に応える |
| `JsEngine` | スクリプトの評価、登録関数の呼び出し、例外と位置の受け渡し |
| `TextSystem` / `TextLayout` | 文字の計測、改行、カーソル位置、表示用のテキストや字形の決定 |
| `Scene` / `Command` | 論理座標、倍率と順序付き描画命令を受け、実際の描画先に出力する |
| `Event` / `Viewport` | 物理座標や OS の入力形式を共通の論理座標とイベントへ変換する |

## 実装

- [macOS](../crates/velix-shell-macos/src/macos/mod.rs) は AppKit と JavaScriptCore をメインスレッドで使います。描画結果は Core Graphics に渡し、テキスト入力やアクセシビリティは AppKit の API に接続します。
- [iOS](../crates/velix-shell-ios/src/ios) は UIKit と JavaScriptCore を使用します。指ごとの識別子、安全領域、回転、キーボードが覆う高さを処理します。
- [Android](../crates/velix-shell-android) は Java の Activity と JNI、Rust、QuickJS を接続します。Java 側がライフサイクル、入力メソッド、支援技術などを受け持ちます。JNI では所有者とスレッドを保ち、画面終了後の呼び出しを区別します。
- [Windows](../crates/velix-shell-windows) は Win32 のメッセージを `windows` クレートで直接扱い、QuickJS と CPU レンダラーをメインスレッドで使います。画素は GDI で表示します。Linux と同じく [velix-desktop](../crates/velix-desktop) を共有します。ビルドと動作は未確認です。
- [Web](../crates/velix-shell-web) は Rust を WASM にビルドし、ブラウザの JavaScript と Canvas を使用します。DOM は入力や読み上げ、診断にも利用します。[公開する入力欄](../crates/velix-shell-web/web/accessibility.js) は編集と読み上げで共有し、Engine から渡した 64 ビットの番号で対応付けます。[入力の監視](../crates/velix-shell-web/web/text-input.js) は編集先を切り替えるときに解除します。
- [Linux](../crates/velix-shell-linux) は winit で Wayland と X11 のウィンドウを扱い、QuickJS と CPU レンダラーをメインスレッドで使います。Engine の組み立てとキーの扱いは、Windows と共有する [velix-desktop](../crates/velix-desktop) にあります。
- [Headless](../crates/velix-shell-headless) は QuickJS、Parley と CPU レンダラーで PNG を作成します。単発テスト時には時計を明示的に進めます。

## 新しいホストを追加するとき

ホストのライフサイクルと終了時の所有権を決め、イベントを共通型に変換します。次にテキスト計測、Scene の描画、IME、読み上げ、アセットを接続します。CLI の `Driver` でビルド対象、収集、配布と起動を定義します。開発接続と同梱版を分離し、共通のカウンターと入力例で比較します。

実装単位の進捗は [プラットフォーム対応表](platform-support.md) に記録します。
