# 入力欄の補助

自動入力、確定キーの表示、大文字化、自動修正を、`Input` と `TextArea` の欄ごとに指定します。名前と値は HTML と同じです。

```tsx
import { Input, state } from "velix";

const email = state("");

<Input
	value={email.value}
	type="email"
	autoComplete="username"
	enterKeyHint="next"
	onInput={(event) => (email.value = event.value)}
/>;
```

| 属性 | 値 | 省略時 |
|---|---|---|
| `autoComplete` | `off`、`username`、`current-password`、`new-password`、`one-time-code`、`name`、`given-name`、`family-name`、`email`、`tel`、`url`、`organization`、`street-address`、`address-level1`(都道府県)、`address-level2`(市区町村)、`postal-code`、`country-name`、`cc-number` | OS に任せる |
| `enterKeyHint` | `enter`、`done`、`go`、`next`、`previous`、`search`、`send` | 検索欄は検索、ほかは通常 |
| `autoCapitalize` | `none`、`sentences`(文の先頭)、`words`(単語の先頭)、`characters`(すべて) | 文章の欄は `sentences`、ほかは `none` |
| `autoCorrect` | `true`、`false` | `email` と `url` は `false`、ほかは OS に任せる |

- 変わるのは画面のキーボードの表示と候補です。確定キーは、どの表示でも `onKeyDown` に `Enter` として届きます。
- どれも OS への希望です。OS、キーボード、利用者の設定によっては従いません。
- 知らない値は、書いていないものとして扱います。
- iOS と Web が対応します。ほかのホストは無視します。

## iOS

- `previous` に当たる表示がないため、通常の表示になります。
- 保存したパスワードを候補に出すには、アプリと Web サイトを結び付ける設定(Associated Domains)が別に必要です。Velix はまだ設定しません。

## Web

- ブラウザの `autocomplete`、`enterkeyhint`、`autocapitalize`、`autocorrect` 属性として渡します。`autoComplete` を省略した欄では、自動入力を使いません。

[TextArea](text-area.md)
