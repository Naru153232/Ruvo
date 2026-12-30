# .env の値と API キー

`.env` に書いた値は、設定を足さずにアプリで読めます。

```dotenv
# .env（アプリの直下。Git に入れない）
OPENAI_API_KEY=sk-...
RUVO_PUBLIC_API_URL=https://api.example.com
```

```tsx
const key = import.meta.env.OPENAI_API_KEY;
```

`ruvo/env` から import しても読めます。

```tsx
import { OPENAI_API_KEY, RUVO_PUBLIC_API_URL } from "ruvo/env";
```

`ruvo dev`、`check`、`build` は、名前だけの型の宣言 `src/ruvo-env.d.ts` を作るので、エディターで名前が補完されます。
名前は `.env`、`.env.local`、`.env.example` と `publicEnv`、`secretEnv` から集めます。このファイルは Git に入れて構いません。
`.env` を足した直後に `ruvo dev` を起動していれば、保存したときに作り直します。
`import * as` と default の import、依存パッケージからの import はできません。

コードが参照した値だけがアプリに入ります。

**アプリに入った値は、配布したアプリや Web の画面を持つ人なら取り出せます。** 暗号化や難読化はしません。

- 使える API、アプリやドメイン、使用量の上限を、キーを発行したサービスで制限してください。
- DB のパスワード、管理用の鍵、課金に上限を付けられないキーは読まないでください。
  [サーバーに置く形](credentials.md)を使います。
- `.env` に `RUVO_PUBLIC_` 以外の名前があると、ビルド時に名前を並べて警告します。

## 使える名前

A〜Z で始め、A〜Z、0〜9、`_` だけを使います。`RUVO_` で始まる名前は、CLI の設定と混ざらないように
`RUVO_PUBLIC_` だけを使えます。`RUVO_PUBLIC_` の名前に `SECRET`、`PASSWORD`、`PASSWD`、`PRIVATE_KEY`、
`ACCESS_TOKEN`、`REFRESH_TOKEN`、`CREDENTIAL` を含むとエラーにします。

## 使える名前を限る（任意）

うっかり参照した値が入らないようにするには、`secretEnv` を書きます。書いたアプリでは、
`publicEnv` と `secretEnv` に並べた名前だけを読めます。値は書かず、名前だけを書きます。

```ts
// ruvo.config.ts の defineConfig に追加する
publicEnv: ["RUVO_PUBLIC_API_URL"],
secretEnv: ["OPENAI_API_KEY"],
```

`secretEnv: []` にすると、`publicEnv` の名前だけになります。

## 値を読む順

| コマンド | 優先する順 |
|---|---|
| `dev` | 環境変数、`.env.local`、`.env` |
| `build`、`check`、`lint`、`test`、`inspect`、`benchmark` | 環境変数、`.env` |

- `secretEnv` を書かない場合、同じ名前の環境変数が `.env` より優先します。CI では環境変数で値を渡せます。
  `.env` の書き方に誤りがあると、警告してそのファイルを読み飛ばします。
- `secretEnv` を書いた場合、`publicEnv` とともに空なら、どのファイルも読みません。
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
