# セットアップとキャッシュ

## どの処理を省けるか

`velix setup macos ios android web headless` は開発ホストだけを準備します。対象を限定でき、アプリのソースは不要です。`velix dev` は必要なら初回に同じ処理を行います。`--frozen` はキャッシュ照合に失敗した場合にビルドを始めません。

`velix build` は開発接続のないホストを別に用意します。[選択する機能](decisions/features.md) が変わらなければ、アプリの TSX、CSS、素材や表示名を変更しても同じホストを再利用できます。Android の Java の変換結果と Rust のライブラリはまとめてキャッシュします。APK の組み立てと署名、Apple のアプリ情報の更新と署名など、アプリごとの工程は毎回行います。

## 保存先

既定のルートは `~/.velix` です。`VELIX_HOME` を指定するとルートを変更できます。

| 場所 | 役割 |
|---|---|
| `engines/<platform>/<key>/` | ホストと manifest.json。開発用と配布用はキーが異なる |
| `build/` | 開発用の Cargo 中間生成物 |
| `build-debug/`、`build-balanced/`、`build-size/`、`build-speed/` | 配布用のモード別 Cargo 中間生成物 |
| プロジェクトの `dist/` | アプリ固有の配布出力と、上書き・削除を保護する記録 |

`velix cache --verify` はホストのファイル内容を照合します。表示する容量はホストのファイル長の合計です。全体の使用量や整理候補は次のコマンドで確認できます。

## 容量を調べる

```sh
velix cache --usage
velix cache --usage --json
velix cache --prune
velix cache android --prune --limit-mib 512 --json
```

- `--usage` は `engines` の記録とホスト、4 種類の中間生成物を場所ごとに集計します。通常ファイルの長さを合計し、ハードリンクは名前ごとに数えます。リンク先やプロジェクトの `dist` は含めません。OS のディスク使用量とは異なる場合があります。
- `--prune` はホスト本体の合計を既定で 1,024 MiB まで減らす候補を表示します。上の最後の例は Android 全体のホストだけを 512 MiB に収める案です。中間生成物を消す処理はありません。
- JSON の `beforeBytes` と `afterBytes` は整理前と整理後のホスト容量です。`protected` は各種類の最新世代の数、`candidates` は古い順の候補です。`applied` で実行の有無、`overLimitBytes` で最新を残すため超過する量を確認できます。

## 古い世代を整理する

まず `--prune` で対象を確認してください。削除する場合だけ、同じ引数に `--apply` を加えます。実行時に候補を計算し直します。途中でビルドした場合は、直前の候補と変わることがあります。

- OS、CPU、成果物名、機能と最適化の組み合わせごとに、最後に保存した世代を残します。旧版は記録のない項目をまとめて扱います。`--limit-mib 0` でも最新の世代は残します。
- 古いソースに戻した際に `--frozen` が失敗する場合は、必要な版で `velix setup` をやり直してください。配布用ホストは `velix build` で再構築できます。
- `dev`、`setup`、`test`、`build` の実行中には整理を始めません。旧 CLI や外部のツールでの利用中も整理を避けてください。
- 異常を検出した場合は `velix cache --verify` で対象を特定します。手作業で追加したファイルは別の場所に保管し、再度 `setup` または `build` を実行してください。

[容量の設計判断](decisions/cache.md) に保護条件と制約をまとめています。

## 再利用の条件

[キーの計算](../crates/velix-cli/src/cache/key.rs) には rustc、ターゲット、プロファイル、最適化、ビルド用環境変数、Cargo.lock、ワークスペース設定、共通 Rust ソース、対象ホストのソースが入ります。Android では SDK、NDK、Build-Tools と JDK の版も含みます。配布時は有効な Cargo features を含め、使用しない `velix-storage` クレートのソースは除外します。アプリのファイル自体はこのキーに入りません。

保存前と読み出し時にパス、種類、サイズと SHA-256 を確認します。これは破損検出用です。書き込み権限のある第三者を信頼できない場所にキャッシュを置かないでください。複数のビルドが同じ対象を作る場合はロックで順番に処理し、最後に一時ディレクトリを移動します。

## チームや CI での利用

1. ソース、ロックファイル、Rust と OS 用ツールをそろえます。
2. `velix setup web headless` と `velix cache --verify` を実行します。
3. `velix test --frozen --root examples/counter --press ＋ --expect 1` で用意済みのホストを検査します。

環境間で署名鍵、個人の SDK 設定、端末データを共有しないでください。壊れたホストは対象の `setup` または `build` で再作成できます。
