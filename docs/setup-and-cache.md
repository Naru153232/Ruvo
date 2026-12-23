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
| `build-balanced/`、`build-size/`、`build-speed/` | 配布用のモード別 Cargo 中間生成物 |
| プロジェクトの `dist/` | アプリ固有の配布出力と、上書き・削除を保護する記録 |

`velix cache --verify` はホストのファイル内容を照合します。表示する容量はホストのファイル長の合計です。中間生成物のディスク利用量は `du -sh ~/.velix/*` などで確認できます。現時点で古い世代の自動削除や容量上限はありません。

## 再利用の条件

[キーの計算](../crates/velix-cli/src/cache/key.rs) には rustc、ターゲット、プロファイル、最適化、ビルド用環境変数、Cargo.lock、ワークスペース設定、共通 Rust ソース、対象ホストのソースが入ります。Android では SDK、NDK、Build-Tools と JDK の版も含みます。配布時は有効な Cargo features を含め、使用しない `velix-storage` クレートのソースは除外します。アプリのファイル自体はこのキーに入りません。

保存前と読み出し時にパス、種類、サイズと SHA-256 を確認します。これは破損検出用です。書き込み権限のある第三者を信頼できない場所にキャッシュを置かないでください。複数のビルドが同じ対象を作る場合はロックで順番に処理し、最後に一時ディレクトリを移動します。

## チームや CI での利用

1. ソース、ロックファイル、Rust と OS 用ツールをそろえます。
2. `velix setup web headless` と `velix cache --verify` を実行します。
3. `velix test --frozen --root examples/counter --press ＋ --expect 1` で用意済みのホストを検査します。

環境間で署名鍵、個人の SDK 設定、端末データを共有しないでください。壊れたホストは対象の `setup` または `build` で再作成できます。
