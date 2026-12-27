# 026 Windows のウィンドウと入力

## 背景と課題

Windows のホストには、ウィンドウ、画面ごとの倍率、マウスと指とペン、キー、IME、読み上げ、クリップボード、画像の展開が必要です。Engine は CPU で画素を描くので、GPU の API は必須ではありません。

## 検討した方法

| 方法 | 利点 | 課題 |
|---|---|---|
| Linux と同じ winit と softbuffer | 2 つのホストの処理がそろう | IME の変換中の位置や取り消し、UI Automation の要素の提供をメッセージ単位で扱えない |
| WinUI 3 や WPF | 部品、IME、読み上げがそろう | 実行環境の導入が必要。部品の仕組みが Engine と重なる |
| Win32 を `windows` クレートで直接扱う | OS 標準の DLL だけで動く。IMM32 と UI Automation を必要な形で扱える | メッセージの処理を自分で保守する |

## 採用した方法と理由

Win32 を `windows` クレートで直接扱います。依存は既にロックファイルにある版を使います。画素は `SetDIBitsToDevice` で RGBA のまま渡し、色の位置だけを伝えて並べ替えを省きます。描く時期は `DwmFlush` で画面の更新に合わせ、枠の移動やメニューで OS がメッセージを処理する間だけタイマーで描きます。画像の展開は WIC で、乗算済みの RGBA にしてから縮めます。

Engine の組み立て、キーの繰り返し、編集のショートカット、同梱ファイルの読み込みは [ruvo-desktop](../../crates/ruvo-desktop) で Linux と共有し、[ruvo-shell-windows](../../crates/ruvo-shell-windows) には Windows の違いだけを置きます。

## 制約と見直す条件

Windows の環境がないため、mingw でビルドし、Wine で起動と操作を確かめた範囲です。操作部品とダイアログは [033](native-controls.md) のとおり、OS のコモン コントロールを重ねます。日本語入力は IMM32 を直接扱います。読み上げは Linux と同じ AccessKit の木を ruvo-desktop で作り、accesskit_windows で UI Automation に渡します。UI Automation の要素を自作しないのは、COM の要素と出来事の通知を保守する量が大きいためです。GDI への転送が律速になる場合は、DXGI のスワップチェーンに切り替えます。
