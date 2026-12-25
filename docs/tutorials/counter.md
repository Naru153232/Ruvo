# カウンターを 2 ずつ増やす

Ruvo のリポジトリで `ruvo dev macos web --root examples/counter` を実行します。どちらか片方だけでも試せます。初期状態のソースは [App.tsx](../../examples/counter/src/App.tsx) と [App.css](../../examples/counter/src/App.css) です。

1. 画面で「＋」を一度押し、表示を 1 にします。別のホストの表示は 0 のままです。
2. `src/App.css` の `#2563eb` を `#047857` に置き換えて保存します。両方の画面で色が変わり、数字はそのままです。
3. `src/App.tsx` で `increment` の中身を次のように変更します。

```ts
/** 1 回の操作で 2 増やす。 */
function increment(): void {
	count.value += 2;
}
```

もう一度「＋」を押すと 1 から 3 になります。以前の値を識別できるよう、`const count = state(0)` の変数名とコンポーネントの構造は維持してください。

## エラーから戻す

一時的に `count.value = "文字";` と書いて保存します。型が数値と一致しないため、ファイルと行番号が表示されます。`count.value += 2;` に戻すと再検査され、成功時に診断が消えます。変更がない場合は画面を描き直さず、診断だけを消します。

## テストに残す

別のターミナルから `examples/counter` に移動して次を実行します。テストは毎回 0 から始まります。

```sh
ruvo test --press ＋ --press ＋ --expect 4
ruvo test --press ＋ --press − --expect 1
ruvo test --press ＋ --press リセット --expect 0
```

期待値をわざと 5 に変えると、コマンドは失敗して終了コード 1 を返します。比較するのは支援技術に公開しているラベルです。音声や物理タップのテストには対象の OS も使ってください。
