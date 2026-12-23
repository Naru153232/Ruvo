# CLI

> 状態: 設計段階（未実装）。コマンドの形は予定です。

CLI のバイナリ名は `velix` です。`crates/velix-cli` に置く予定です。

## コマンド

```sh
velix setup [platform]          # 初回の準備（Engine の事前コンパイルとキャッシュ）
velix dev <platform>            # 開発サーバーを起動し、Engine に接続する
```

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

## 内部の構成

プラットフォームごとに「準備」「起動」「接続」の処理があります。これらは差し替えられる形にします。

監視、変換、送信は全プラットフォーム共通です。

## 通信

CLI は WebSocket サーバーになります。Engine は CLI に接続します。メッセージの形は [開発中の更新の流れ](dev-update-flow.md) を参照してください。

## 関連ページ

- [キャッシュと初回セットアップ](setup-and-cache.md)
- [対応プラットフォームと開発順](platforms.md)
