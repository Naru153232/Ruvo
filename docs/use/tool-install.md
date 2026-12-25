# ツールの導入

足りない開発ツールは、Ruvo が導入コマンドを表示して `[y/N]` で許可を確認してから導入します。`y` 以外は何も実行しません。

アプリの npm の依存（`ruvo`、TypeScript など）と、npm 版の CLI に必要な Ruvo のソースは、確認せずに自動で入れます（[依存の自動インストール](../cli.md#依存の自動インストール)）。

## いつ確認するか

| 場面 | 調べるもの |
|---|---|
| `ruvo doctor` | 共通の道具と、標準の起動先（Mac は macOS、ほかは Web）。`ruvo doctor android` のように指定するとその対象 |
| `ruvo dev`、`build`、`setup`、`test` | その対象のビルドに必要な道具 |
| `ruvo check`、`lint` | Node.js |
| `node scripts/install.ts` | Rust |

対話できない端末（CI など）と `--json` では尋ねません。`--yes`（`-y`）を付けると確認を省いて導入します。`sudo` のパスワードと、Android SDK や winget の使用許諾は、そのまま自分で入力します。

## OS ごとの方法

| 道具 | macOS | Windows | Linux | 入手先 |
|---|---|---|---|---|
| Rust と Cargo | rustup の公式スクリプト | `winget install --id Rustlang.Rustup --exact` | rustup の公式スクリプト | <https://rustup.rs> |
| Rust のターゲット | `rustup target add …` | 同じ | 同じ | <https://rustup.rs> |
| Node.js 22 以上 | `brew install node` | `winget install --id OpenJS.NodeJS.LTS --exact` | 手動 | <https://nodejs.org/ja/download> |
| TypeScript | アプリの依存として自動で入る | 同じ | 同じ | <https://www.typescriptlang.org/download> |
| C コンパイラー | Xcode のコマンドラインツール | MSVC（下の行） | `apt-get`、`dnf`、`pacman`、`zypper` | <https://gcc.gnu.org/install/> |
| MSVC と Windows SDK | - | winget の Visual Studio Build Tools | - | <https://visualstudio.microsoft.com/ja/downloads/> |
| Apple SDK（macOS） | `xcode-select --install` | - | - | <https://developer.apple.com/xcode/resources/> |
| Xcode（iOS） | 手動（App Store） | - | - | <https://apps.apple.com/app/xcode/id497799835> |
| iOS Simulator | `xcodebuild -downloadPlatform iOS` | - | - | <https://developer.apple.com/documentation/xcode/installing-additional-simulator-runtimes> |
| Java 17 | `brew install --cask temurin@17` | winget の Temurin 17 | 各パッケージ管理の OpenJDK 17 | <https://adoptium.net/temurin/releases/> |
| Android SDK、NDK | `sdkmanager`。なければ Android Studio を `brew` で導入 | `sdkmanager`。なければ winget | `sdkmanager`。なければ手動 | <https://developer.android.com/studio> |
| Android の仮想端末 | 手動 | 手動 | 手動 | <https://developer.android.com/studio/run/managing-avds> |
| ブラウザ（任意） | 手動 | 手動 | 手動 | <https://www.google.com/chrome/> |

`brew` や `winget` がない場合は、入手先だけを表示します。導入した直後の Rust と Node.js は、端末を開き直さなくても使えます。ほかの道具が見つからないままなら、端末を開き直してください。

## PATH への追加

次に開く端末でも使えるように、置き場所が PATH にないときは追加する内容を表示して `[y/N]` で確認します。`ruvo path`、`ruvo doctor`、導入の直後、`node scripts/install.ts` で確認します。

| 対象 | Cargo と `ruvo`、`adb`（Android SDK の platform-tools）、Windows の Node.js |
|---|---|
| zsh | `~/.zshrc`（`ZDOTDIR` があればその中）に追記 |
| bash | macOS は `~/.bash_profile`、ほかは `~/.bashrc` に追記 |
| fish | `~/.config/fish/conf.d/ruvo.fish` に追記 |
| その他のシェル | `~/.profile` に追記 |
| Windows | 利用者の環境変数 `Path` に追加 |

rustup などが追加済みの場合は尋ねません。元に戻すには、追記された行か `Path` の項目を削除します。
