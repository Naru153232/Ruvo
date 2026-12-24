# クリップボードを読み書きする

`velix/device` の `Clipboard` は、文字列と PNG 画像を扱います。どの操作もボタンを押した処理から呼びます。

```ts
if (Clipboard.isReadable()) {
	const text = await Clipboard.readText(); // なければ null
	const image = await Clipboard.readImage(); // PNG のバイト列か null
}
await Clipboard.writeText("こんにちは");
```

| 操作 | 内容 |
|---|---|
| `isAvailable()` | 文字列を書けるか |
| `isReadable()` | 読み取りと画像に対応するか。中身は読まない |
| `writeText(text)` | 64 KiB までの文字列を書く |
| `readText()` | 文字列を読む |
| `readImage()` / `writeImage(png)` | 4 MiB までの PNG を読み書きする |

- iOS、macOS、Android、対応するブラウザが対象です。OS やブラウザが許可を求め、断られると `denied` になることがあります。
- 読んだ内容は信頼せず、ログに残さないでください。
- 試験には `velix/clipboard-mock` の `createClipboardMock` を使います。
