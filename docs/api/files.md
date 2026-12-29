# アプリにテキストファイルを残す

下書きや読書メモを一件ずつ保存するには、`ruvo/device` の `FileSystem` を使います。小さな配色や動作の設定には [Storage](storage.md) があります。**どちらもアプリ側で暗号化しません。パスワードや認証情報、機密情報は保存しないでください。**

## 最小の例

`src/App.tsx` に貼り、「メモを保存」を押します。ファイルに書いた内容を読み返して表示します。この例ではボタンを押すたびに同じファイルを更新します。ヘッドレス試験のときだけメモリを使います。

```tsx
/** アプリ専用の下書きを保存してから、読み取った本文を表示する。 */
import { Button, Text, View, state } from "ruvo";
import { DeviceError, FileSystem, Platform, createMemoryFileSystem } from "ruvo/device";

const files = Platform.is("headless") ? createMemoryFileSystem() : FileSystem;

/** 書き込み中の再実行を止め、保存と再読み込みの結果を表示する。 */
export default function App() {
	const status = state("未保存");
	const busy = state(false);

	/** 内容を差し替える対象を一つの名前に固定する。 */
	async function save() {
		if (busy.value) return;
		busy.value = true;
		try {
			await files.writeText("下書き.txt", "雨のち晴れ", { overwrite: true });
			status.value = (await files.readText("下書き.txt")) ?? "見つかりません";
		} catch (error) {
			status.value = error instanceof DeviceError ? error.message : "保存に失敗しました";
		} finally {
			busy.value = false;
		}
	}

	return (
		<View>
			<Button disabled={busy.value} onPress={() => { void save(); }}>メモを保存</Button>
			<Text>{status.value}</Text>
		</View>
	);
}
```

[読書ノート](../../examples/navigation/src/App.tsx) で「波の手紙」を開き、メモを保存してから起動し直すと、「メモ」タブから復元した内容を読めます。削除するには「メモを修正」から「メモを削除」「削除する」の順に押します。ファイル API がないときは編集画面に案内を出してメモリで動作します。読み込みや保存でエラーが起きたときは再試行できます。

## 使える操作

`ruvo/files` からも同じ `FileSystem` と型 `TextFileSystem`、`WriteOptions`、`DeviceTask`、`DeviceErrorCode` を読み込めます。

| 操作 | 戻り値 | 動作 |
|---|---|---|
| `FileSystem.isAvailable()` | `boolean` | 必要な API の有無。残容量や許可は操作ごとに判定 |
| `FileSystem.list()` | `DeviceTask<string[]>` | 名前を UTF-16 の順に列挙。空なら `[]` |
| `FileSystem.readText(name)` | `DeviceTask<string \| null>` | 未作成は `null`、空ファイルは `""` |
| `FileSystem.writeText(name, text)` | `DeviceTask<void>` | 新規作成。同名なら `exists` で失敗し、元の内容を保持 |
| `FileSystem.writeText(name, text, { overwrite: true })` | `DeviceTask<void>` | 既存ファイルを差し替え。未作成なら作成 |
| `FileSystem.compareAndSwapText(name, expected, text)` | `DeviceTask<boolean>` | 現在の本文が `expected` と一致したときだけ差し替えて `true`。不一致なら何も書かず `false`。`expected` が `null` なら未作成のときだけ作成 |
| `FileSystem.readBytes(name)` | `DeviceTask<Uint8Array \| null>` | 画像などをバイト列で読む。未作成は `null` |
| `FileSystem.writeBytes(name, data, options?)` | `DeviceTask<void>` | バイト列を保存。上書きの規則は `writeText` と同じ |
| `FileSystem.remove(name)` | `DeviceTask<void>` | その名前だけを削除。未作成でも成功 |
| `createMemoryFileSystem()` | `Required<TextFileSystem>` | 呼び出すたびに独立した試験用領域を作成。終了時に消滅 |

- 1 領域に 128 件まで、名前は 96 バイトまで、テキストの本文は 256 KiB までです。名前と本文は UTF-8 で数えます。本文の先頭の BOM、改行、空白は保持します。
- バイト列は 4 MiB までです。`writeBytes` は呼び出した時点の `Uint8Array` を複製するので、保存が終わる前に元の配列を書き換えても、保存する内容は変わりません。
- 名前は一階層です。空、先頭のドット、前後の空白、制御文字、`/`、`\`、`:`、不正な Unicode を拒否します。大文字と小文字や Unicode の合成形を別の名前として扱います。
- `await` の前に戻り値を変数に入れると `cancel()` で中止できます。直後の中止は処理を開始しません。開始後は確定前にも確認しますが、OS やブラウザに渡して確定した変更は戻せません。一覧を読んでからの更新など、複数操作の一括確定はできません。
- 名前や本文をエラーに含めません。`DeviceError` の `code` が `exists` なら別の名前を選ぶか、利用者の確認後に上書きします。`corrupt` は読み取れない内容です。`denied`、`unavailable`、`too_large`、`busy`、`invalid`、`io`、`cancelled` は [設定と共通の対処](storage.md) を参照してください。失敗時は入力を残します。

## 保存先と権限

| 環境 | 保存範囲と制限 |
|---|---|
| macOS と iOS | Application Support のアプリ用領域。配布時はアプリ ID 別。実機での検証は未実施 |
| Android | アプリ内部のファイル領域。共有ストレージの許可は求めません |
| Web | [オリジン専用ファイルシステム](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system) で配布パス別に保存。`/index.html` と `/` は同じ領域。セキュアコンテキストで [書き込み](https://developer.mozilla.org/en-US/docs/Web/API/FileSystemFileHandle/createWritable) と [Web Locks](https://developer.mozilla.org/en-US/docs/Web/API/Web_Locks_API) が必要 |
| ヘッドレス | 実ファイルは非対応。テストでは明示的に `createMemoryFileSystem()` を利用 |

開発用は CLI が生成するプロジェクト識別値で配布用と分けます。Web の開発中はホスト名とポートも合わせてください。ブラウザのサイトデータ消去やアプリのアンインストールで失われる場合があります。任意の OS パス、利用者の書類フォルダ、他アプリのファイルを開く API は提供していません。領域の分離は誤操作を防ぐためのもので、同じ OS ユーザーやオリジンの別コードからの秘匿は保証しません。

[設計の根拠](../decisions/files.md) ・ [API 一覧](README.md)
