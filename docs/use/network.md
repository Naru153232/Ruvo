# 外部のサーバーと通信する

`ruvo/device` の `Network.request()` で、https の宛先に文字列を送り、応答を受け取れます。Cookie、認証情報、キャッシュを暗黙に使いません。

## 最小の例

次の例を `src/App.tsx` に置きます。代役を使うため、外部には接続しません。

```tsx
/** 架空の応答で、通信の成功と失敗の表示を確かめる。 */
import { Button, Text, View, state } from "ruvo";
import { DeviceError } from "ruvo/device";
import { createNetworkMock } from "ruvo/network-mock";

const network = createNetworkMock(({ url }) =>
	url.endsWith("/greeting") ? { body: '{"text":"こんにちは"}' } : "timeout");

/** 受け取った値の型を確かめてから表示する。 */
export default function App() {
	const label = state("未取得");

	/** 応答の状態と、通信の失敗を分けて扱う。 */
	async function load() {
		try {
			const answer = await network.request("https://example.com/greeting");
			const data = answer.json() as { text?: unknown };

			label.value = answer.ok && typeof data.text === "string" ? data.text : "読めない応答です";
		} catch (error) {
			label.value = error instanceof DeviceError ? error.message : "処理に失敗しました";
		}
	}

	return (
		<View>
			<Button onPress={() => { void load(); }}>あいさつを読む</Button>
			<Text>{label.value}</Text>
		</View>
	);
}
```

実際に通信するときは、代役の代わりに `import { Network } from "ruvo/device"` を使います。

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `Network.isAvailable()` | ホストが通信に対応するか。接続できることは保証しません |
| `Network.request(url, options)` | `DeviceTask<NetworkResponse>`。`cancel()` で受信を止めます |

| `options` | 内容 |
|---|---|
| `method` | `GET`（省略時）、`HEAD`、`POST`、`PUT`、`PATCH`、`DELETE` |
| `headers` | 名前と値の組。64 件、合計 16 KiB まで |
| `body` | UTF-8 で 1 MiB までの文字列。`GET` と `HEAD` には指定できません。`content-type` を省略すると `text/plain;charset=UTF-8` です |
| `timeout` | 応答を読み終えるまでの上限。1 から 120,000 ミリ秒で、省略時は 30,000 |

応答は `status`、`ok`、小文字の名前で引く `headers`、文字列の `body` と、本文を読む `json()` を持ちます。400 以上の状態でも失敗にはならないので、`ok` を確かめてください。`json()` の値の型は、使う前に確かめてください。

## 失敗したとき

| `DeviceError.code` | 意味 |
|---|---|
| `unavailable` | この環境では通信できない |
| `invalid` | 宛先、方法、ヘッダー、本文の指定が不正 |
| `too_large` | 送る内容か応答が上限を超えた |
| `timeout` | 時間内に終わらなかった |
| `cancelled` | 中止した、または画面を読み込み直した |
| `busy` | 同時に送れる 16 件を超えた |
| `corrupt` | 応答が UTF-8 でない、または `json()` で読めない |
| `io` | 接続、証明書、CORS、転送などの失敗。詳しい理由は区別しません |

## 制限

- 宛先は `https://` だけです。日本語などの文字は `encodeURIComponent()` で変換してください。利用者名を含む宛先と `#` 以降は指定できません。
- 転送（3xx）はたどらず `io` になります。認証用のヘッダーが別の宛先に渡ることを防ぐためです。
- `Cookie`、`Host`、`Origin` など、接続の管理に使うヘッダーは指定できません。応答の `Set-Cookie` は渡しません。
- 応答は 4 MiB までの UTF-8 の文字列です。画像などのバイナリと転送が必要なら、標準の [`fetch`](npm-libraries.md#ブラウザ標準の機能) を使います。逐次の受信には対応しません。
- Web では、相手のサーバーが CORS で許可した場合だけ応答を読めます。
- ヘッドレスでは `isAvailable()` が `false` になります。macOS と iOS のホストでは OS の `NSURLSession`、Android では `HttpURLConnection` を使います。Android の同梱版は、通信を使うアプリにだけ INTERNET 権限を入れます。
- API キーなどの秘密をソースに書かないでください。配布したアプリから読み取れます。共通のキーはサーバーに置き、[利用者ごとの短期の認証情報](credentials.md)で呼びます。

[設計判断](../decisions/services.md) ・ [端末操作の API](../api/device.md)

## Windows と Linux

Windows と Linux も対応しました。`HTTP_PROXY` などの環境変数のプロキシを使います。
