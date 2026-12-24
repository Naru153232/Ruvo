# リモート通知の端末トークンを得る (iOS)

`velix/push` の `Push.register()` で APNs に登録し、サーバーに送る端末トークンを受け取ります。通知の表示の許可と、押されたときの処理は `velix/notifications` を使います。

```ts
import { Permissions } from "velix/notifications";
import { Push } from "velix/push";

/** 表示の許可を得てから登録し、トークンを自分のサーバーに送る。 */
export async function enablePush(send: (token: string) => Promise<void>): Promise<void> {
	await Permissions.request("notifications");
	await send(await Push.register());
	// トークンは OS が変えることがある。
	Push.onToken((token) => { void send(token); });
}
```

| 呼び出し | 結果 |
|---|---|
| `register()` | 16 進の端末トークン |
| `unregister()` / `isRegistered()` | 登録の解除と状態 |
| `onToken(listener)` | トークンが変わったとき |

実機での受信には、`aps-environment` を含む署名が要ります。CLI は今シミュレーター向けのアドホック署名だけなので、未対応です。
