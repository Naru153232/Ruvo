# iOS と Android の画面を検査する

CLI で同梱版をビルドし、OS が公開した要素の名前や座標から画面を操作します。ホストの実装をテスト用に差し替えません。カウンター、文字入力、読書ノート、配色設定、和の色見本の 5 本を使います。

[開発環境](getting-started/README.md) を準備し、リポジトリ直下で次のコマンドを実行します。

```sh
npm ci --prefix packages/velix
cargo build --release --locked -p velix-cli
target/release/velix devices
```

## iOS

```sh
target/release/velix doctor ios
xcodegen --version
node scripts/verify-ios.mjs
```

Xcode、iOS 17 以降の iPhone シミュレーター、XcodeGen が必要です。[実行スクリプト](../scripts/verify-ios.mjs) は、利用できる機種と OS を選び、データを引き継がずに新しい検査専用端末を作ります。参照する機種と OS を指定するときは、引数に既存の端末の UDID を一つ渡します。元の端末上で操作しません。検査終了時に作成した端末だけを削除します。

[XCTest](../scripts/mobile/ios/Tests/VelixTests.swift) のターゲットは [設定](../scripts/mobile/ios/project.yml) から一時生成します。テストは各アプリの識別子から同梱版を開き、実際のボタン名とテキストの存在を確かめます。文字入力の検査はソフトウェアキーボードを使います。

## Android

```sh
target/release/velix doctor android
adb devices
node scripts/verify-android.mjs emulator-5554
VELIX_TEST_ROTATE=1 node scripts/verify-android.mjs emulator-5554 counter
```

`emulator-5554` を起動済みの検査用 AVD のシリアル番号に置き換えます。`adb` が PATH にない場合は `ADB` に実行ファイルの場所を指定します。[実行スクリプト](../scripts/verify-android.mjs) は仮想端末であることを確認し、検査ごとに異なるアプリ ID を使います。入力の直前に対象のウィンドウを照合します。実行中は端末をほかの作業に使わないでください。

末尾に `counter`、`input`、`navigation`、`preferences`、`device` の名前を並べると対象を絞れます。横画面の検査を有効にするときは自動回転を有効にした AVD を使います。検査はエミュレーターを 90 度ずつ合計 4 回回し、元の向きに戻します。検査のためにインストールした APK は終了時にアンインストールします。

## 確認する動作

| サンプル | 確認内容 |
|---|---|
| カウンター | 0 → 1 → 2、ホームからの復帰、1 への減算と 0 へのリセット。回転時も数値とタップ位置が一致 |
| 文字入力 | 表示名に `Sora72` を入力、挨拶の更新、消去ボタンが無効になること。iOS は編集中の領域とボタンが重ならないことも確認 |
| 読書ノート | 本棚 → 波の手紙 → メモ編集 → 詳細 → 本棚。Android は OS の「戻る」を使用。続けて `Sea82` を保存し、再起動後に「メモ」タブから開く。削除の取り消し、削除、再起動後の空の一覧を確認 |
| 配色設定 | ダークを選び、保存後にアプリを再起動して設定を復元し、初期化 |
| 和の色見本 | 藍色から茜色への変更、`#AC3546`、読み仮名と選択中の状態を照合。コピー操作は行わない |

仮想端末のタップと OS が公開する要素を検証する試験です。実機での触感、音声読み上げ、かな漢字変換は別に検証します。開発中の差し替えと復旧については [確認記録](verification.md) を参照してください。
