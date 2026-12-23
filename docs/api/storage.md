# 配色と設定を保存する

小さな設定を次の起動まで残すには `velix/storage` を使います。キーと値は文字列です。**暗号化しないため、パスワード、認証情報、機密情報は保存しないでください。** この API はファイルのパスを受け取りません。

## 最小の例

次の例を `src/App.tsx` に貼り付けます。「ダークを保存」を押すと書き込んだ値を読み直します。ヘッドレス試験のときだけ専用のメモリを使います。

```tsx
/** 一つの設定を書き込み、読み出した値を表示する。 */
import { Button, Text, View, state } from "velix";
import { Platform } from "velix/device";
import { DeviceError, Storage, createMemoryStorage } from "velix/storage";

const settings = Platform.is("headless") ? createMemoryStorage() : Storage;

/** 保存先を使えなければ理由を表示する。 */
export default function App() {
	const message = state("未設定");

	/** 二つの処理を順に待ち、読み出せた値だけを表示する。 */
	async function save() {
		try {
			await settings.set("theme", "dark");
			const theme = await settings.get("theme");
			message.value = theme ?? "未設定";
		} catch (error) {
			message.value = error instanceof DeviceError ? error.message : "保存に失敗しました";
		}
	}

	return (
		<View>
			<Button onPress={() => { void save(); }}>ダークを保存</Button>
			<Text>{message.value}</Text>
		</View>
	);
}
```

[配色設定のサンプル](../../examples/preferences/src/App.tsx) では起動時の読み込み、二重操作の防止、処理の中止、初期設定への復帰も行います。

```sh
velix dev macos --root examples/preferences
velix dev web --port 8080 --root examples/preferences
```

「ダーク」を選んで「設定を保存しました」と表示されたら、終了して同じコマンドで起動します。Web はブラウザで同じページを再読み込みしても確認できます。「初期設定に戻す」は `remove("theme")` を実行し、端末の配色に従います。

## Storage

| 操作 | 戻り値 | 動作 |
|---|---|---|
| `Storage.isAvailable()` | `boolean` | 保存先を使える見込み。実際のアクセス権や空き容量は操作ごとに判定 |
| `Storage.get(key)` | `DeviceTask<string \| null>` | 未登録は `null`。空文字は `""` |
| `Storage.set(key, value)` | `DeviceTask<void>` | 1 キーを追加または更新。変化がなければ書き換えを省略 |
| `Storage.remove(key)` | `DeviceTask<void>` | 1 キーを削除。未登録でも成功 |
| `createMemoryStorage()` | `StringStorage` | 同じ操作を備えた独立したメモリ領域を作成。プロセス終了で消滅 |

`DeviceTask<T>` は `Promise<T>` として `await` でき、完了前に `cancel()` を呼び出せます。呼び出し直後に中止すると処理を開始しません。実行中に中止したときは、後から届く結果を捨てます。OS が確定した変更の取り消しは保証できません。コンポーネントを閉じるときは進行中の操作を中止し、失敗も処理してください。

1 キーは UTF-8 で 96 バイト以内、値は 65,536 バイト以内です。空のキー、空白だけのキー、制御文字を含むキー、不正な Unicode を拒否します。1 領域は最大 256 件、JSON に変換した状態で 1 MiB までです。改行や引用符などのエスケープも容量に含まれます。同時に未完了にできるネイティブ要求は 64 件です。

### 失敗したとき

`error instanceof DeviceError` の場合は `error.code` で判定します。エラー文には値や端末のパスを付けません。

| `code` | 原因と対処 |
|---|---|
| `unavailable` | 保存先を提供しない環境。必要なら画面で機能を無効化 |
| `denied` | 端末やブラウザが拒否。設定変更を強制せずに案内 |
| `invalid` | キーや値の型・文字に問題があるため入力を確認 |
| `too_large` | キー・値・件数や領域の上限、または端末の空き容量を確認 |
| `busy` | 同時実行の上限やファイルの使用中。処理を待ってから再試行 |
| `cancelled` | 操作を中止。不要になった画面に結果を反映しない |
| `corrupt` | 保存内容の形式に問題があるため、既存データを保持して停止 |
| `io` | その他の読み書き失敗。成功表示を出さず、再試行の機会を提供 |

### 保存される範囲と権限

| 環境 | 保存先・制約 |
|---|---|
| macOS | ユーザーの Application Support 内。配布用のビルドではバンドル ID ごとに分ける |
| iOS | アプリコンテナの Application Support 内。配布用のビルドではバンドル ID を使用 |
| Android | アプリ専用の files ディレクトリ内。外部ストレージへのアクセスは不要 |
| Web | ブラウザの `localStorage`。同一オリジンの配布パスごとに分け、末尾の `index.html` は省略。クエリと URL のフラグメントは共有 |
| ヘッドレス | `Storage.isAvailable()` は `false`。テスト用に `createMemoryStorage()` を明示的に選択 |

開発中はプロジェクトの正規化したルートごとに分けます。移動したり別のフォルダにコピーしたりすると別の領域になります。Web の開発ではオリジンも一致する必要があります。再起動後も同じ領域にするには `--port` を固定してください。ポートを共用しても別プロジェクトの設定は自動で読み込みません。パスやプロジェクトによる区分には、同一オリジンの他のスクリプトからのアクセスを防ぐ機能はありません。

配布用アプリにはプロジェクトごとに別の [`appId`](configuration.md) を設定してください。既定の ID が同じアプリは、保存領域を共有したり、インストール時に互いを更新したりする可能性があります。ブラウザのデータ削除やアプリ削除で設定が消えることがあります。バックアップ、複数キーの一括更新、タブ間の同時変更の統合は提供しません。

## 端末の状態

`velix/device` から読み取れます。ホストが既に把握している画面情報を使うため、追加の権限ダイアログは出ません。

| API | 内容 |
|---|---|
| `Platform.name`、`Platform.is("ios")` | `macos`、`ios`、`android`、`web`、`headless`、`unknown` の判定 |
| `SystemTheme.current` | 現在の `light` または `dark`。情報がない場合は `light` |
| `SystemTheme.subscribe(listener)` | 配色の変更だけを通知。戻り値は購読を解除する関数 |
| `Keyboard.height`、`Keyboard.visible` | ソフトキーボードによる画面下端の重なりを論理ピクセルと真偽値で返す。重なりを報告しない環境では 0 と `false` |
| `Keyboard.subscribe(listener)` | 重なりの高さが変化したときだけ通知。戻り値は購読を解除する関数 |

表示を更新するコンポーネントでは `useViewport()` の `colorScheme`、`keyboardHeight` も利用できます。`Keyboard.visible` は物理キーボードの有無や入力欄のフォーカスを示しません。

[実装の判断](../decisions/storage.md) ・ [SDK のテスト](../../packages/velix/test/storage.test.ts) ・ [エンジンのテスト](../../crates/velix-engine/tests/storage.rs)
