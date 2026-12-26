# サンプルを試す

Ruvo のソースのルートで実行します。開発を終えるときは Ctrl+C を押します。インストールの手順は [導入](../getting-started/README.md) にあります。

| サンプル | 確認すること | コマンド |
|---|---|---|
| [Hello](../../examples/hello/src/App.tsx) | 論理画面の寸法、安全領域、モジュールの状態 | `ruvo dev macos --root examples/hello` |
| [カウンター](../../examples/counter/src/App.tsx) | CSS、クリック、状態保持、日本語、リセット | `ruvo dev macos web --root examples/counter` |
| [名前の入力](../../examples/input/src/App.tsx) | 入力欄、挨拶、フォーカス、無効なボタン | `ruvo dev web --root examples/input` |
| [星を結ぶ](../../examples/touch/src/App.tsx) | 同時に触れた指の識別、ドラッグ、取り消し、角度の計算 | `ruvo dev ios android --root examples/touch` |
| [動きを比べる](../../examples/motion/src/App.tsx) | 時間指定、ばね、再生中のリセット、動きの軽減 | `ruvo dev macos --root examples/motion` |
| [読書ノート](../../examples/navigation/src/App.tsx) | [画面遷移](../api/router.md)、タブ、検索、[メモの保存と復元](../api/files.md) | `ruvo dev web --root examples/navigation` |
| [画面の配色](../../examples/preferences/src/App.tsx) | [設定の保存](../api/storage.md)、再起動時の復元と初期化 | `ruvo dev macos --root examples/preferences` |
| [和の色見本](../../examples/device/src/App.tsx) | [色コードのコピーと触覚](../api/device.md)、[数値変換の遅延読み込み](../compiler.md) | `ruvo dev ios --root examples/device` |
| [お茶の時間](../../examples/notifications/src/App.tsx) | [許可の確認と通知の投稿](../api/notifications.md) | `ruvo dev ios android --root examples/notifications` |
| [旅の一枚](../../examples/camera/src/App.tsx) | [写真のプレビュー](../api/camera.md)、撮り直し、消去 | `ruvo dev android web --root examples/camera` |
| [いまの座標](../../examples/location/src/App.tsx) | [位置の一回取得](../api/location.md)、中止、消去 | `ruvo dev web --root examples/location` |
| [要約サービス](../../examples/session/src/App.tsx) | [共通の API キーを持たないログインと利用](../use/credentials.md)、ログアウト | `ruvo dev web --root examples/session` |

## 画面なしで操作する

```sh
ruvo setup headless
ruvo test --root examples/hello --press "Count: 0" --expect "Count: 1"
ruvo test --root examples/counter --press − --expect -1
ruvo test --root examples/input --expect こんにちは --expect 表示名
ruvo test --root examples/touch --expect 星を結ぶ --expect '最大 0 点'
ruvo test --root examples/motion --press 再生 --expect '100 %'
ruvo test --root examples/navigation --press 波の手紙 --press メモを書く --expect メモを編集
ruvo test --root examples/preferences --press ダーク --expect ダーク表示
ruvo test --root examples/device --press 常磐色 --expect '#24634F'
ruvo test --root examples/device --press 数値を見る --press 茜色 --expect '172, 53, 70'
ruvo test --root examples/notifications --expect 非対応
ruvo test --root examples/camera --expect 旅の一枚 --expect この環境では利用できません
ruvo test --root examples/location --expect いまの座標 --expect この環境では利用できません
```

「星を結ぶ」で夜空を押すと見本の星座が消え、触れた位置に星が出ます。動かした順序が入れ替わっても、`pointerId` を使って同じ星を追跡します。最後の指を離すと見本が戻り、記録をリセットできます。現在の点とこれまでの最大点数は画面を閉じるまでの値です。[複数指の自動テスト](../../crates/ruvo-engine/tests/multitouch.rs) は指を OS に取り消されたときの表示も検査します。

名前の入力例では実際の画面で「なぎさ」と打ち、挨拶が変わることを確認できます。Tab で「入力を消す」へ移り Enter を押すと初期状態に戻ります。未入力時はこのボタンを押せません。

読書ノートでは「波」で絞り込み、「波の手紙」の詳細でメモを保存すると「メモ」タブにも表示されます。戻ると検索語が残ります。Web では `#/books/sea` の URL を新しいタブで開いても同じ本が見えます。検索語はサンプルの実行中だけ保持します。メモは本ごとにアプリ専用のファイルに保存し、再起動時に復元します。「メモを修正」から「メモを削除」を選ぶと、削除を確定する前に編集に戻れます。ファイルを使えない環境とヘッドレスでは、編集画面に案内を出して実行中だけメモを保持します。

画面の配色では、初めに「端末に合わせる」が選択されます。「ダーク」にしてアプリを再起動すると、選択が復元されます。ヘッドレスではメモリ内で変更を試せます。終了すると設定は消えます。

## 手元で変更する

例の `tsconfig.json` はリポジトリの SDK を参照します。外に持ち出す場合は `ruvo init my-example` を実行し、作成先の `src` に必要な例の TSX と CSS をコピーしてください。
