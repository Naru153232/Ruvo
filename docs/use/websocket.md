# サーバーと続けて送受信する

`ruvo/websocket` の `Socket.connect()` で、`wss://` の宛先と文字列を送受信できます。

```tsx
/** 届いた文字列を表示し、ボタンで送る。 */
import { Button, Text, View, state } from "ruvo";
import { Socket, type SocketConnection } from "ruvo/websocket";

export default function App() {
	const message = state("未接続");
	let connection: SocketConnection | undefined;

	/** 開いた後だけ send できる。 */
	function start() {
		connection = Socket.connect("wss://example.com/live", {
			onOpen: () => { connection?.send("こんにちは"); },
			onMessage: (data) => { message.value = data; },
			onError: (error) => { message.value = error.message; },
			onClose: (code) => { message.value = `閉じました (${code})`; },
		});
	}

	return (
		<View>
			<Text>{message.value}</Text>
			<Button onPress={start}>接続</Button>
			<Button onPress={() => connection?.close()}>切断</Button>
		</View>
	);
}
```

## 決まり

- 宛先は `wss://` です。暗号化しない `ws://` は、設定の [`allowHttp`](network.md#http-で通信する) で許したアプリだけが使えます。ユーザー名と `#` のある宛先は `invalid` になります。
- 文字列だけを扱います。一件は 512 KiB までです。バイナリを受け取ると接続は失敗します。
- 同時に開けるのは 4 つです。超えると `busy` を投げます。
- `send` は開いた後だけ使えます。開く前と閉じた後は `unavailable` を投げます。
- `close` の番号は 1000 か 3000 から 4999 です。
- 切れても自動ではつなぎ直しません。必要なら `onClose` で `connect` を呼びます。
- `Socket.isAvailable()` は、実行中の環境で使えるかを返します。headless では使えません。
- ブラウザは接続元のサーバーの制限と、ページの内容の制限に従います。
