# 素材の再利用とアプリ破棄後のメモリ

2026 年 12 月 26 日、Apple M5、メモリ 32 GB、macOS 27.2.1、Rust 1.100.1 で確認しました。
対象は 0.1.14 の開発中のコードです。修正前の `0d05c96a` と、修正を統合した `5e7b25df` を比較しました。
以下の試験は測る範囲が異なります。各行の値を足してアプリ全体の削減量にはできません。

## 何が減ったか

| 試験 | 測ったもの | 修正前 | 修正後 |
| --- | --- | ---: | ---: |
| 1 MiB の素材を変更せずに再変換 | 差分 1 回で確保した累計バイト数 | 1,170,306 B | 121,563 B |
| 8 MiB の素材を変更せずに再変換 | 差分 1 回で確保した累計バイト数 | 8,510,338 B | 121,563 B |
| 同じ書体を 100 回再登録 | 初回登録後から増えた Rust の生存確保量 | 52,942,576 B | 0 B |
| 画像 100 件の取得を頼んですぐに親要素を削除 | 模擬ホストが取得を開始した件数 | 100 件 | 6 件 |
| 同じ画像を 100 行で表示 | Android ホストが模擬 OS に展開を依頼した回数 | 100 回 | 1 回 |

- **変換**　debug ビルドの単独テストで `System` に対する確保要求を集計しました。模擬 PNG を読み込む
  `entry.ts` を変更対象として 10 回再処理し、素材の差分が毎回空であることを確かめ、その平均をとりました。
  展開や転送は含みません。8 MiB の素材では初回の出力を捨てた後に残る増分も 16,780,646 B から 8,391,775 B になりました。
- **書体**　単独テストで Monaco.ttf（529,148 B）を登録し、毎回 `trim` した後に確保量から解放量を引きました。
  初回分は保持しています。計測対象は Rust のアロケーターを通った領域です。
- **画像の取得**　異なる URL を使い、外部通信は行っていません。修正後は開始済みの 6 件を中止し、
  残る 94 件は開始しませんでした。中止できないホストでは応答が届くまで取得枠を保持し、結果を捨てます。
- **画像の展開**　512 × 512 の RGBA8 を返す模擬 OS で、同じ内容の依頼をまとめました。
  macOS の debug ビルドでテストを 1 件ずつ別プロセスで各 5 回実行し、`/usr/bin/time -l` で観測した
  最大 RSS の中央値は 122.47 MiB から 23.55 MiB になりました。Android 端末上の使用量や速度は未測定です。

## 破棄した後に残るもの

ヘッドレスで 1 万行の一覧を全行生成して初回描画まで進め、アプリを破棄してから次の生成に移ります。
修正前のコードに Apple の自動解放プールだけを加えた比較では、プロセスを各観測点で待機させ、
macOS の `heap -s` で次の結果を得ました。ヒープの合計には試験プログラムと OS の確保分も含みます。

| 破棄した回数 | 追加前の NSURL | 追加後の NSURL | 追加前のヒープ | 追加後のヒープ |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 886 | 102 | 2,758,640 B | 2,563,872 B |
| 50 | 39,302 | 102 | 11,892,000 B | 2,562,848 B |
| 100 | 78,502 | 102 | 21,212,800 B | 2,562,848 B |

常駐量（RSS）には解放済みで確保器が再利用のために保持するページも含まれます。全行生成で
RSS が増えたときに `vmmap -summary` の `Malloc Large (empty)` にも大きな領域がありました。
ヒープ上の一時オブジェクトが減っても、RSS が初回の値まで戻るとは限りません。

## 確認コマンド

リポジトリのルートで実行します。最初の 4 件は共有・解放の動作を検査します。
`remount` はアプリを破棄した直後、`soak` は同じアプリを更新しながら現在の RSS を KiB で出します。
取得できない場合は JSON の `null` を出します。これらのコマンドだけでは OS のオブジェクト数は取得できません。

```sh
cargo test --locked -p ruvo-compiler assets_are_shared_until_replaced
cargo test --locked -p ruvo-engine --test font_assets --test remote_images
cargo test --locked -p ruvo-shell-android --test images decodes_repeated_rows_once
cargo test --locked -p ruvo-text-parley
cargo run --release --locked -p ruvo-shell-headless --example perf -- remount plain 100
cargo run --release --locked -p ruvo-shell-headless --example perf -- remount virtual 100
cargo run --release --locked -p ruvo-shell-headless --example perf -- soak 100000
cargo test --release --locked -p ruvo-engine --test endurance -- --ignored --nocapture --test-threads=1
```

[耐久試験](../crates/ruvo-engine/tests/endurance.rs)は、通常の計測に加えて意図的に JS 側に値を残し、
増加を検出できることも Linux と macOS で試せます。測定中の他プロセスの負荷や OS のメモリ回収によって
RSS は変動します。実装の詳細は[描画領域とモジュールの寿命](decisions/memory.md)を参照してください。
