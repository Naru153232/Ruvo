# 010 端末の戻る操作とルーター

## 課題

履歴を持たない画面でも端からのスワイプを奪うと、アプリで実装したドラッグやスクロールを妨げます。非表示の画面を保持している場合、古い画面の操作が新しい画面を閉じるおそれもあります。

## 判断と根拠

- [ルーター](../../packages/ruvo/src/navigation/router.ts) は選択中のタブに戻り先がある場合だけ、最前面の画面のノードに真偽値の `ruvoBack` を設定します。この属性はホストとの内部の取り決めです。履歴、パス、下書きは OS に渡しません。画面名で照合すると、同じパスを複数回開いたときに区別できません。
- [Engine](../../crates/ruvo-engine/src/input.rs) はこのノードがツリーに属し、表示と入力が有効な間だけ番号を返します。Android の戻る操作と iOS で確定した操作は、共通の `GoBack` の押下と解放を経由します。各 OS で直接履歴を書き換えると、画面側でのキーの処理や取り消しを飛ばしてしまいます。
- [iOS ホスト](../../crates/ruvo-shell-ios/src/ios/back.rs) は [UIKit の画面端の認識器](https://developer.apple.com/documentation/uikit/uiscreenedgepangesturerecognizer) を初めて戻れる画面で作ります。認識中の通常入力は [UIKit のキャンセル](https://developer.apple.com/documentation/uikit/uigesturerecognizer/cancelstouchesinview) を Engine に伝えます。前面でなくなるとき、画面やレイアウトの方向が変わったときは操作を中止します。
- [支援技術から閉じる操作](https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityperformescape%28%29) は [対象の照合](../../crates/ruvo-engine/src/semantics.rs) を行い、現在の画面に属する読み上げ要素が操作された場合に限って一つ戻ります。処理後に画面が変わったかを返します。
- 指を離してから戻る動きが終わるまでの予約は、操作を始めたルーターと最前面の画面に結び付けます。別の画面に移った後に届いた通知では履歴を変えません。履歴を外れた画面の表示と動きの記録は、退出の動きが終わったら一緒に解放します。

## 制約と見直す条件

iOS では指を離した時点で移動量と速度を見て一回だけ確定します。[距離と速度の基準](../../crates/ruvo-shell-ios/src/back.rs) は Ruvo で選んだ値です。移動中のプレビューや画面内の水平スクロールと競合するアプリを扱うときは認識の優先順位と中断処理を再検討します。左端からの操作は [XCTest](../../scripts/mobile/ios/Tests/RuvoTests.swift) で、左右の向きは Rust で検査します。

[ルーターの使い方](../api/router.md) ・ [履歴、入力と非表示画面のテスト](../../crates/ruvo-engine/tests/navigation.rs)
