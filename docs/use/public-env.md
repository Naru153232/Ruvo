# アプリで使う公開設定

アプリに入れてよい名前を `ruvo.config.ts` に登録します。省略したリストは空として扱います。
設定がなければ、アプリから `.env` の値やビルドを実行する環境の値を読むことはできません。

```ts
// ruvo.config.ts の defineConfig に追加する
publicEnv: ["RUVO_PUBLIC_API_URL"],
```

```dotenv
# .env（アプリの直下。Git に入れない）
RUVO_PUBLIC_API_URL=https://api.example.com
```

```tsx
const url = import.meta.env.RUVO_PUBLIC_API_URL;
```

`ruvo/env` から名前を指定して読み込むこともできます。

```tsx
import { RUVO_PUBLIC_API_URL } from "ruvo/env";
```

登録した名前のうちコードが参照した値だけが入ります。**アプリや Web の配布物から値を取り出せます。**
パスワード、管理用の鍵、認証トークンなどは登録せず、[サーバーに置きます](credentials.md)。

名前を登録すると、`ruvo dev`、`check`、`build` などの実行時に、その名前だけで型宣言
`src/ruvo-env.d.ts` を作ります。値は書き込みません。設定を変えたら `ruvo check` を実行してください。
すべての登録を外した場合も、以前に生成した宣言から名前が消えます。自分で作った同名のファイルは上書きしません。
`import * as` と default の import、依存パッケージからの import はできません。

## 以前のアプリの移行

`ruvo check --fix` は未指定の `publicEnv` と `secretEnv` に空の配列を補います。
登録済みの名前は保ちます。`.env` や実行環境から登録する名前を自動で選ぶことはありません。
アプリで参照する公開用の名前を確認してください。

これまでは `secretEnv` を省くと、未登録の名前も参照できました。これからは既存アプリでも
登録が必要です。次の手順で移行してください。

1. `import.meta.env` と `ruvo/env` の参照を調べ、公開できない値をサーバー側に移す。
2. 公開してよい名前を `RUVO_PUBLIC_` で始まる名前にそろえ、`publicEnv` に登録する。
   コードと `.env`、CI の環境変数も同じ名前にする。
3. `ruvo check` を実行する。未登録の名前や値の不足があれば、診断に従って設定を直す。

以前の公開用の名前を変更できない場合は、互換用の `secretEnv: ["LEGACY_LABEL"]` に明示します。
名前に反して、この指定でも値は配布物から読めます。CLI は登録した名前を警告に出します。
`secretEnv: []` と省略時の動作は同じです。

## 使える名前

名前は 100 文字以内で、A〜Z、0〜9、`_` だけを使います。`publicEnv` では `RUVO_PUBLIC_` の後に
1 文字以上が必要です。`SECRET`、`PASSWORD`、`PASSWD`、`PRIVATE_KEY`、`ACCESS_TOKEN`、
`REFRESH_TOKEN`、`CREDENTIAL` を含むとエラーになります。`secretEnv` の名前は英大文字で始め、
CLI が使う `RUVO_` で始まる名前は指定できません。

## 値を読む順

| コマンド | 優先する順 |
|---|---|
| `dev` | 環境変数、`.env.local`、`.env` |
| `build`、`check`、`lint`、`test`、`inspect`、`benchmark` | 環境変数、`.env` |

- 名前の登録がなければ、どのファイルも読みません。登録がある場合は、ファイルの書き方の誤りもエラーです。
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
アプリのコードでは `import.meta.env[name]`、分割代入、`Object.keys(import.meta.env)` はエラーです。
値を埋め込んだファイルの変換結果は `.ruvo` に保存しません。

依存パッケージの `import.meta.env` は互換用の `MODE`、`PROD`、`DEV`、`SSR` だけを持ちます。
アプリに登録した `RUVO_PUBLIC_API_URL` などを依存パッケージから読んでも `undefined` になります。

## 以前に作ったアプリの `.gitignore`

`ruvo init` は既存の `.gitignore` を変えません。以前に作ったアプリでは、次の行を追記してください。

```gitignore
.env
.env.*
!.env.example
```

すでに Git に入れたファイルは、追記しても追跡が続きます。`git rm --cached .env` で追跡をやめ、
書いていた秘密の値は作り直してください。
