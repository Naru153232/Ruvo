# CLI

> 状態: `setup` と `dev` は実装あり（PR #1、main には未統合）。対応は `macos`、`ios`、`web`、確認用の `headless`。Web は Chromium で確認済みです。`create`、`doctor`、`check` は統合担当（Codex）が実装中で、PR #1 には含みません。Mac とシミュレーターでの起動は未確認です。

CLI のバイナリ名は `velix` です。`crates/velix-cli` に置きます。

## コマンド

```sh
velix setup [platform]          # 初回の準備（Engine の事前コンパイルとキャッシュ）
velix dev <platform>            # 開発サーバーを起動し、Engine に接続する
```

共通のオプションは次のとおりです。

- `--source` または環境変数 `VELIX_SOURCE`: 元になるソースの場所を指定します。全コマンドで使えます。
- `dev` のオプション:
  - `--root`: プロジェクトのルート。既定は `.`（カレントディレクトリ）です。
  - `--entry`: 起点のファイル。既定は `src/App.tsx` です。

`setup` で platform を省略できるのは、macOS 上だけです。

`dev` は、対応するキャッシュがない場合はビルドしません。`velix setup` を実行するよう案内して終了します（PR #1 の時点）。初回の `dev` で準備とキャッシュ検査を自動で行う機能は、Codex が手元で実装済みです（main には未統合）。

動作確認用の platform として `headless` があります。画面を持たない環境で、接続と更新の流れを確かめるために使います。

`<platform>` には次の値を指定します。

- `ios`
- `android`
- `macos`
- `windows`
- `linux`
- `web`

## 各プラットフォームでの動き（予定）

最終的に、次のように自動で起動します。

| platform | 起動するもの |
|---|---|
| `ios` | iOS シミュレーター |
| `android` | Android エミュレーター |
| `web` | ブラウザ |
| `macos`、`windows`、`linux` | アプリ |

仕様書 23 章にある、ほかのコマンドは次のとおりです（予定）。

| コマンド | 内容 | 担当 |
|---|---|---|
| `velix create <name>` | プロジェクトの作成（テンプレート、TypeScript 設定、SDK 設定） | 統合担当（Codex） |
| `velix doctor [platform]` | 開発環境の診断。不足と解決手順を表示 | 統合担当（Codex） |
| `velix check` | 型とコードの検査 | 統合担当（Codex）。Compiler 担当と連携 |
| `velix devices [platform]` | 利用できるデバイスの一覧 | CLI 担当 |
| `velix build <platform>` | 配布用の成果物の作成（`--optimize` に size または speed、`--format` に apk、aab、ipa など） | CLI 担当 |
| `velix init`、`test`、`format`、`lint`、`clean`、`cache`、`inspect`、`benchmark`、`upgrade`、`version`、`help` | 補助のコマンド | 未定 |

仕様書の例では、`velix dev` を引数なしで実行すると、最後に使ったターゲットか利用できるターゲットを選べます。複数のターゲットは `velix dev ios web` のように並べます。

`velix dev ios` と `velix dev web` の準備と起動は CLI が担当します。ホストの担当は、ビルド方法と接続先・トークンの渡し方を CLI に伝えます。

## 内部の構成

プラットフォームごとに「準備」「起動」「接続」の処理があります。これらは差し替えられる形にします。

監視、変換、送信は全プラットフォーム共通です。

## 通信

CLI は WebSocket サーバーになります。Engine は CLI に接続します。メッセージの形は [開発中の更新の流れ](dev-update-flow.md) を参照してください。

## 関連ページ

- [キャッシュと初回セットアップ](setup-and-cache.md)
- [対応プラットフォームと開発順](platforms.md)
