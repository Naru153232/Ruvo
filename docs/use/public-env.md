# 公開設定 (.env)

接続先の URL のように、配布してもよい設定をアプリに入れます。値はアプリを持つ人なら読めます。
API の秘密鍵、DB のパスワード、署名の合言葉は書かないでください。これらはサーバーや CI に置きます。

```dotenv
# .env（アプリの直下）
RUVO_PUBLIC_API_URL=https://api.example.com
```

```ts
// ruvo.config.ts の defineConfig に追加する
publicEnv: ["RUVO_PUBLIC_API_URL"],
```

```tsx
const apiUrl = import.meta.env.RUVO_PUBLIC_API_URL;
```

## 公開される条件

名前が `RUVO_PUBLIC_` で始まり（以降は英大文字、数字、`_`）、`publicEnv` に同じ名前を書いた値だけを
読めます。名前に `SECRET`、`PASSWORD`、`PASSWD`、`PRIVATE_KEY`、`ACCESS_TOKEN`、`REFRESH_TOKEN`、
`CREDENTIAL` を含むとエラーにします。名前の検査だけでは、値が安全かどうかは分かりません。
両方の条件を満たす値は公開されます。

## 値を読む順

| コマンド | 優先する順 |
|---|---|
| `dev` | 環境変数、`.env.local`、`.env` |
| `build`、`check`、`lint`、`test`、`inspect`、`benchmark` | 環境変数、`.env` |

- `publicEnv` が空なら、どのファイルも読みません。
- 参照した名前の値がどこにもなければ、エラーで止まります。空の値（`NAME=`）は指定ありです。
- 値を変えた後は、`dev` の端末で `c` を押すか、`dev` を起動し直してください。`.env` と `.env.local` の保存は端末に知らせます。
  次のビルドでは必ず新しい値を使います。
- 名前がドットで始まるファイルは `import` できません。
- `.env` と `.env.*` は Git に入れません。例を共有するときは、公開できる値だけを `.env.example` に書きます。

## ファイルの書き方

- 1 行に `NAME=値`。行頭の `export ` は読み飛ばします。`#` で始まる行はコメントです。
- `"…"` か `'…'` で囲むと中の文字をそのまま使います。エスケープと複数行はありません。
- 囲まない値は前後の空白を除き、空白の後の `#` からはコメントです。
- `$名前` の展開、コマンドの実行、ほかのファイルの読み込みはしません。
- 同じ名前を 2 回書くとエラーです。ファイルは UTF-8 で 64 KiB まで、値は 8 KiB までの 1 行です。
- 誤りの表示はファイル名と行番号だけで、値は出しません。

## 参照の書き方

`import.meta.env.名前` と直接書いた場所を、ビルド時に文字列へ置き換えます。
`import.meta.env[name]`、分割代入、`Object.keys(import.meta.env)`、依存パッケージからの参照はエラーです。
値を埋め込んだファイルの変換結果は `.ruvo` に保存しません。

## 以前に作ったアプリの `.gitignore`

`ruvo init` は既存の `.gitignore` を変えません。以前に作ったアプリでは、次の行を追記してください。

```gitignore
.env
.env.*
!.env.example
```

すでに Git に入れたファイルは、追記しても追跡が続きます。`git rm --cached .env` で追跡をやめ、
書いていた秘密の値は作り直してください。
