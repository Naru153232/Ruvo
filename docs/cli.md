# CLI

> 状態: 一部実装（未マージ）。CLI は `claude/project-thread-iv0ono` ブランチに実装されています。今動くのは `macos`（macOS 上のみ）と `headless` だけです。本物の Engine と Compiler との結合は未確認です。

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

`dev` は、対応するキャッシュがない場合はビルドしません。`velix setup` を実行するよう案内して終了します。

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

`velix dev ios` と `velix dev web` の準備と起動は CLI が担当します。ホストの担当は、ビルド方法と接続先・トークンの渡し方を CLI に伝えます。

## 内部の構成

プラットフォームごとに「準備」「起動」「接続」の処理があります。これらは差し替えられる形にします。

監視、変換、送信は全プラットフォーム共通です。

## 通信

CLI は WebSocket サーバーになります。Engine は CLI に接続します。メッセージの形は [開発中の更新の流れ](dev-update-flow.md) を参照してください。

## 関連ページ

- [キャッシュと初回セットアップ](setup-and-cache.md)
- [対応プラットフォームと開発順](platforms.md)
