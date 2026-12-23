# 015 位置情報の一回取得

## 背景と課題

[初期仕様の第 24 章](../initial-specification.md) にある `Location.current()` を提供します。利用者の許可と、端末が測位できるかは別々に扱います。個人の行動を推測できる値を、画面表示だけで暗黙に集めることを避けます。

## 検討した方法

Web の `getCurrentPosition` は一件だけ必要な場合に簡単に使えますが、開始後に取り消す手段がありません。継続的に測位する API は、停止し忘れた場合に位置を繰り返し受け取ります。今回は、SDK の[ブラウザ用実装](../../packages/velix/src/location-web.ts) の内部で `watchPosition` を開始し、最初の応答か中止で必ず `clearWatch` を呼びます。[W3C Geolocation の位置取得と停止](https://www.w3.org/TR/geolocation/#clearwatch-method)

## 決定

- 位置を求める[操作](../../packages/velix/src/location.ts)は、通知や撮影と共通の押下の記録を消費します。許可状態の照会だけでは位置を取得しません。Web の監視は背面に移ったときも停止します。
- Web では高精度を要求せず、過去の値の再利用を要求しません。測位に 15 秒、許可待ちを含む SDK の待機に 30 秒の上限を設けます。タイマーは実行環境の停止や負荷で遅れる場合があります。[Geolocation のオプション](https://www.w3.org/TR/geolocation/#position_options_interface)
- [境界での検査](../../packages/velix/src/location-data.ts) は緯度、経度、水平精度、取得時刻を検証した上で 0.01 度単位に丸めます。緯度・経度のずれをそれぞれ最大 0.005 度と見込み、水平精度に 800 m を加えて目安として表示します。高度、方位、速度、識別子、測位元のエラー文は渡しません。SDK は履歴を保存しません。
- [テスト用の代役](../../packages/velix/src/location-mock.ts) は OS に触れず、実際と同じ検査と丸めを使います。位置情報の型や代役だけを使うアプリにブラウザの測位処理は入りません。実行時 npm 依存や Rust 依存は追加していません。

## 制約と見直す条件

Web のアプリは自分でブラウザの API を呼び出すこともできます。SDK は信頼するアプリのための補助で、同じ JS 実行環境の任意のコードを隔離する機能は持ちません。より詳しい位置、連続測位、背面での測位を導入する場合、目的の提示、利用者の選択、停止手段、保存期間、個別の OS 権限を再検討します。

[API と試し方](../api/location.md) ・ [アプリ例](../../examples/location/src/App.tsx)
