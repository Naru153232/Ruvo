# 0.1.0 のベンチマーク

測定日は 2026 年 12 月 24 日（日本時間）です。[長期目標](PERFORMANCE.md) と区別するため、測定した環境と区間を記載します。時間の単位は特記がなければ ms、p95 は小さい順に並べて件数の 95% を切り上げた順位です。

[集計結果を JSON で読む](benchmarks/results/initial.json)

## 環境

- macOS 27.2.1、Apple M5、arm64、メモリ 32 GB。Rust 1.100、Node.js 24.13、npm 11.6、TypeScript 5.9.3、Xcode 27.3。
- macOS と iOS シミュレーターは OS の JavaScriptCore と CPU 描画。iPhone 18 Pro、iOS 27.2。Web はアプリ内ブラウザの JS、WebAssembly と Canvas。
- Android は Pixel 10 Pro の AVD、API 37、arm64-v8a、16 KB ページ、JDK 17、NDK 28.2.13676358。QuickJS をアプリに同梱。実機での計測は含みません。
- ベンチマークのコマンドはリポジトリのルートで実行。準備には [導入手順](docs/getting-started/README.md) を使います。通常のログには端末やパスの情報が入るため、結果には集計値だけを保存します。

## 1. 初回ビルドと再実行

```sh
VELIX_BENCH_COUNT=5 node benchmarks/build.mjs macos web ios android
```

[計測スクリプト](benchmarks/build.mjs) は一時ディレクトリに空の `CARGO_TARGET_DIR` と `VELIX_HOME` を作ります。Cargo のダウンロード済みレジストリと OS のキャッシュは利用します。上から順に測定するため、後の行では前の行が準備したツールや依存を利用する場合があります。setup は開発用ホスト、balanced と size は同梱版のカウンターです。ビルド後にアプリの内容を変えず 5 回再実行します。

| 対象 | 初回 秒 | ピーク RSS MiB | 再実行 平均 | 中央値 | p95 | 容量 バイト |
| --- | --- | --- | --- | --- | --- | --- |
| cli | 27.60 | 2,520 | 110.6 | 84.1 | 216.5 | 10,119,344 |
| setup-macos | 25.07 | 2,884 | 42.1 | 40.8 | 49.6 | — |
| setup-web | 4.78 | 952 | 31.4 | 31.1 | 33.1 | — |
| setup-ios | 23.64 | 2,997 | 44.2 | 42.1 | 52.4 | — |
| setup-android | 24.74 | 2,603 | 46.4 | 46.4 | 47.5 | — |
| balanced-macos | 24.17 | 2,925 | 302.7 | 299.1 | 321.5 | 5,613,839 |
| balanced-web | 4.83 | 913 | 228.4 | 227.1 | 231.9 | 1,188,393 |
| balanced-ios | 22.90 | 3,034 | 299.0 | 295.3 | 315.9 | 5,528,587 |
| balanced-android | 24.21 | 2,409 | 624.7 | 621.0 | 639.1 | 8,217,204 |
| size-macos | 31.96 | 3,300 | 270.3 | 267.3 | 285.5 | 2,474,783 |
| size-web | 5.49 | 977 | 227.0 | 224.4 | 234.8 | 782,675 |
| size-ios | 31.13 | 3,234 | 266.7 | 266.6 | 269.6 | 2,440,187 |
| size-android | 17.89 | 2,960 | 576.3 | 579.4 | 592.5 | 4,604,532 |

最初の実行中に 100 ms ごとに子孫を含む RSS を合算した最大の観測値を掲載します。短いピークを取りこぼしたり共有ページを重複集計したりする可能性があります。容量は CLI のファイル長、または各成果物内のファイル長の合計です。

最終時点の一時領域は 6,395,668 KiB でした。うち Velix の保存先は 5,870,696 KiB で、そこに含まれるホストの保存領域が 51,780 KiB です。CLI の Cargo 出力は 514,732 KiB でした。`du -sk` の値には中間生成物も入ります。測定後はこの一時領域を解放します。

初回・再実行の表は `0a233c7`、待機時のメモリと起動は `b5c0024` のカウンターです。後者は CSS の詳細度の修正を含みます。

Android では Java を再変換していたときの balanced の中央値は 1,435 ms でした。ホストと一緒に Java の変換結果をキャッシュするように変更しました。別の計測回なので、ほかの差や実行時のばらつきも含みます。

## 2. 保存から描画確認まで

```sh
cargo build --release --locked -p velix-cli
target/release/velix setup macos web ios android
for host in macos web ios android; do
	VELIX_BENCH_COUNT=60 node benchmarks/hot-reload.mjs target/release/velix "$host"
done
```

[更新の計測](benchmarks/hot-reload.mjs) は `cd9abd3` の実装で、対象ごとに 1 台ずつ接続し、CSS の色か TSX の見出しを交互に変えます。各 5 回の準備の後に各 60 回を採用しました。表の各列はすべてファイル書き込み直前からの経過時間です。Web は `--no-open` を付けた場合、表示された URL を手動で開きます。

| 対象 | 保存 | 送信 中央値 | 適用 中央値 | 描画 平均 | 描画 中央値 | 描画 p95 |
| --- | --- | --- | --- | --- | --- | --- |
| macos | CSS | 16.66 | 20.93 | 32.00 | 32.91 | 36.46 |
| macos | TSX | 34.45 | 38.98 | 49.71 | 49.94 | 54.18 |
| web | CSS | 16.91 | 21.21 | 31.26 | 32.17 | 35.81 |
| web | TSX | 35.39 | 39.92 | 45.54 | 44.44 | 52.99 |
| ios | CSS | 16.90 | 21.42 | 32.26 | 33.35 | 36.07 |
| ios | TSX | 37.64 | 42.16 | 57.56 | 53.14 | 69.73 |
| android | CSS | 18.16 | 29.71 | 41.92 | 42.60 | 53.61 |
| android | TSX | 38.32 | 49.02 | 58.88 | 59.56 | 71.92 |

送信と適用の時刻は CLI にそれぞれのログが届いた時刻です。監視、型検査が必要なときはその時間、差分変換、通信、描画と確認応答が CLI の出力に届くまでを含みます。Apple はレイヤーへの提出後、Android は描画面への提出成功後、Web は Canvas 描画後の次のフレーム予約で応答します。実際のディスプレイ発光時刻とのずれは測定できません。

比較用に保存した `baseline` は、変更前に同じ端末で各 30 回ずつ測定した集計です。Android の CSS は送信まで 21.21 ms、適用通知まで 45.22 ms、描画確認まで 52.64 ms（いずれも中央値）でした。端末からの返信を早く確認できれば測定の待ち時間も短くなるため、差の全部を描画処理の高速化とは解釈できません。

## 3. アプリの起動と待機

```sh
target/release/velix create target/bench-counter
target/release/velix build macos --root target/bench-counter --optimize size
node benchmarks/idle-macos.mjs target/bench-counter/dist/macos/Velix.app
```

[macOS の待機](benchmarks/idle-macos.mjs) は 800 × 600、倍率 2 のウインドウを開き、5 秒後に `footprint`、続いて 1 秒ごとに 20 回 `ps` を観測します。

物理メモリの集計は 51,496,112 バイトです。画面をコピーする実装で記録した 59,098,288 バイトから約 7.6 MB 減少しました。CPU は表示精度に注意してください。

| 対象 | 平均 | 中央値 | p95 | 最大 |
| --- | --- | --- | --- | --- |
| RSS KiB | 118535.2 | 119600.0 | 119728.0 | 119808 |
| CPU % | 0.0 | 0.0 | 0.0 | 0.0 |

Android は計測専用の仮想端末で、ローカルビルドを入れた直後に同じアプリを停止・起動します。端末名は実際の `adb devices` の表示に合わせます。以下は専用のエミュレーター内でテスト用アプリを上書きします。

```sh
for mode in balanced size; do
	target/release/velix build android --root target/bench-counter --optimize "$mode"
	adb -s emulator-5554 install -r target/bench-counter/dist/android/Velix.apk
	node benchmarks/cold-android.mjs emulator-5554 "$mode"
done
```

| 設定 | 初回 | 平均 | 中央値 | p95 | PSS KiB | RSS KiB |
| --- | --- | --- | --- | --- | --- | --- |
| balanced | 396 | 375.30 | 377.50 | 453.00 | 44,781 | 149,680 |
| size | 515 | 390.23 | 396.50 | 481.00 | 43,126 | 148,064 |

[Android の計測](benchmarks/cold-android.mjs) では `am start -W -S` の `TotalTime` を記録します。初回は別に表示し、次の 30 回は全件で COLD を確認します。プロセスを起動し直してもファイルシステムのキャッシュは残ります。PSS と RSS は最後の起動の 5 秒後に 1 回取得します。システム全体のメモリと区別してください。

## 4. 変換処理と SDK

```sh
cargo run --release --locked -p velix-compiler --example benchmark
node --experimental-strip-types benchmarks/sdk.mjs
```

| 処理 | 平均 | 中央値 | p95 |
| --- | --- | --- | --- |
| counter-full | 0.160 | 0.153 | 0.183 |
| counter-css | 0.084 | 0.083 | 0.090 |
| counter-tsx | 0.096 | 0.096 | 0.102 |
| counter-noop | 0.093 | 0.090 | 0.103 |
| mount-unmount-1000 | 0.534 | 0.493 | 0.816 |
| reverse-1000 | 0.578 | 0.543 | 0.795 |
| mount-unmount-10000 | 4.926 | 4.927 | 6.292 |
| reverse-10000 | 7.488 | 6.004 | 16.205 |
| batch-10000 | 0.440 | 0.430 | 0.492 |

[変換](crates/velix-compiler/examples/benchmark.rs) は 5 回の準備後に 100 回実行します。ファイルの書き込み、公式 TypeScript の型検査、ホストへの送信と描画を含みません。[SDK](benchmarks/sdk.mjs) は 3 回の準備後に Node.js で 30 回実行します。リストを作成して破棄する処理、キー付きの逆順配置、1 万件の状態変更をまとめる処理の所要時間です。Rust 側の処理は含みません。

### 4.1 同じラベルを含むリストの更新

```sh
cargo run --locked --release -p velix-engine --example static_ui
node --experimental-strip-types benchmarks/sdk.mjs
```

[測定用の画面](crates/velix-engine/examples/static_ui.rs) はキー入力のたびに全行の JSX を新しく作ります。各ラベルの後にカウンターを一つ置き、末尾だけ変える場合と全行の文字を変える場合を比べました。`d16dc1f` に同じ計測コードを置いたものと [末端の再利用](docs/decisions/static-ui.md) を適用した版で各 3 回実行し、各回 5 回の準備後に 30 回記録しました。表は各回の中央値と p95 をそれぞれ 3 回分の中央値で示します。[各回の結果](benchmarks/results/static-ui.json)

| エンジン | ラベル数 | 書き換え数 | 変更前の中央値 | 変更後の中央値 | 変更前の p95 | 変更後の p95 |
|---|---:|---:|---:|---:|---:|---:|
| QuickJS | 1,000 | 1 | 4.987 | 1.850 | 5.184 | 1.940 |
| JavaScriptCore | 1,000 | 1 | 2.955 | 0.883 | 3.696 | 0.974 |
| QuickJS | 1,000 | 1,001 | 5.179 | 2.812 | 5.261 | 2.927 |
| JavaScriptCore | 1,000 | 1,001 | 3.087 | 1.225 | 3.841 | 1.846 |
| QuickJS | 10,000 | 1 | 52.386 | 18.997 | 53.533 | 19.627 |
| JavaScriptCore | 10,000 | 1 | 37.892 | 10.732 | 38.794 | 11.165 |

計測範囲は JS エンジンの `event` 呼び出しです。変更命令の回収と内容の照合、Rust のレイアウトと描画は含みません。QuickJS で 1 万行を作り直した場合はこの区間だけでも 60 Hz の 1 フレーム分（約 16.67 ms）を超えます。

Node.js では準備を 3 回とし、同様に 30 回ずつ 3 回実行しました。1 万行で末尾だけを変える場合の中央値は 6.403 ms から 1.795 ms、逆順への変更は 5.775 ms から 2.591 ms、生成と破棄は 4.791 ms から 3.948 ms になりました。

### 4.2 一部のコンポーネントだけの更新

```sh
cargo run --locked --release -p velix-engine --example static_ui
node --experimental-strip-types benchmarks/sdk.mjs
```

行を別々のコンポーネントにした画面で、[コンポーネント単位の再評価](docs/decisions/partial-update.md) の前後を比べました。変更前は `e78b31f` に同じ計測コードを置いたものです。前後を交互に 5 回ずつ実行し、各回で 30 回記録しました。表は各回の中央値と p95 を、それぞれ 5 回分の中央値で示します。[各回の結果](benchmarks/results/partial-update.json)

環境は共有の Linux 仮想マシン（x86_64、4 vCPU、Rust 1.97.0、Node.js 22.24.0）です。1 章の Mac の値とは比べられません。

| 実行環境 | 変更する部分 | 行数 | 評価の回数 | 変更前の中央値 | 変更後の中央値 | 変更前の p95 | 変更後の p95 |
|---|---|---:|---:|---:|---:|---:|---:|
| QuickJS | 末尾の部品だけ | 1,000 | — | 17.086 | 0.516 | 23.397 | 0.606 |
| QuickJS | 末尾の部品だけ | 10,000 | — | 181.671 | 8.495 | 243.275 | 9.303 |
| Node.js | 1 行だけ | 1,000 | 1,001 → 1 | 2.770 | 0.298 | 5.605 | 0.455 |
| Node.js | 1 行だけ | 10,000 | 10,001 → 1 | 34.744 | 0.774 | 46.891 | 1.614 |
| Node.js | 親の見出しだけ | 1,000 | 1,001 → 1 | 2.605 | 1.095 | 5.226 | 2.637 |
| Node.js | 親の見出しだけ | 10,000 | 10,001 → 1 | 27.770 | 15.785 | 36.078 | 17.344 |

QuickJS の計測は `event` の呼び出しで、評価の回数は数えていません。Rust のレイアウトと描画は含みません。一つのコンポーネントが全行を作る 4.1 の画面では評価を省けません。その中央値は 1,000 行で 6.552 ms と 6.548 ms、10,000 行で 74.914 ms と 82.852 ms、1,000 行の全行変更で 9.744 ms と 10.082 ms でした（変更前、変更後の順）。実行ごとのばらつきが大きく、この差が変更によるものかは判断できません。JavaScriptCore では測定していません。

## 5. 反復更新

```sh
for js in quickjs javascriptcore; do
	VELIX_RELOADS=10000 cargo test --release --locked -p velix-engine --test counter "repeated_$js" -- --ignored --nocapture
done
```

[試験](crates/velix-engine/tests/counter.rs) は別プロセスでそれぞれ異なる見出しを使い、更新ごとにボタンを押してカウントと描画命令を検査します。画素への変換や OS のウインドウを含みません。100 回ごとに採取したプロセスの RSS を KiB で掲載します。

| JS | 開始 | 100 回 | 1,000 回 | 5,000 回 | 10,000 回 | 観測最大 |
| --- | --- | --- | --- | --- | --- | --- |
| quickjs | 13,696 | 13,984 | 13,984 | 13,984 | 13,984 | 13,984 |
| javascriptcore | 16,496 | 24,432 | 46,528 | 59,600 | 59,632 | 59,632 |

長時間の端末利用や異なるアプリでの増加を除外できる試験ではありません。性能を比較する場合は [測定条件と未検証の項目](PERFORMANCE.md) を確認してください。

## 6. CPU 描画の 1 フレーム

```sh
cargo run --release --locked -p velix-render-cpu --example redraw
```

[測定用のプログラム](crates/velix-render-cpu/examples/redraw.rs) は、サンプルアプリのボタンと入力欄を順に押し、スクロールして、頼まれたフレームごとの描画時間を記録します。画面は 800 × 600 の 2 倍です。JS、レイアウト、OS への転送は含みません。「長い一覧」は、影のあるカードを 60 枚並べ、見出しに回転する四角形を置いた[合成アプリ](crates/velix-render-cpu/tests/support/feed/src/App.tsx)です。Linux x86_64、4 コアの Xeon 2.10 GHz、Rust 1.97 で、変更のたびに画面全体を描く版を測りました。

| アプリ | フレーム数 | 最初 | 中央値 | p95 |
|---|---:|---:|---:|---:|
| hello | 2 | 3.32 | 0.84 | 1.03 |
| counter | 63 | 2.87 | 0.79 | 0.90 |
| input | 2 | 1.85 | 0.98 | 1.05 |
| motion | 126 | 8.22 | 0.99 | 1.18 |
| navigation | 22 | 4.25 | 1.31 | 2.73 |
| preferences | 6 | 2.83 | 1.68 | 1.78 |
| 長い一覧 | 120 | 24.39 | 15.11 | 21.39 |

この表の preferences は、測定用ホストに設定の保存先がなく、テーマの変更に失敗した画面の値です。ホストの名前を直した後は測り直していません。[部分再描画](docs/decisions/redraw.md)は初期状態では無効で、有効にした値は載せていません。

全アプリの測定後の常駐メモリは 29.9 MiB、最大は 32.6 MiB でした。
