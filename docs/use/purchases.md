# アプリ内課金を使う (iOS の StoreKit 2)

`velix/purchases` の `Purchases` で、App Store Connect に登録した商品を表示し、購入してもらいます。

```tsx
import { Button, Text, View, state, useEffect } from "velix";
import { Purchases } from "velix/purchases";

/** 買い切りの「Pro」を売り、購入済みなら機能を開く。 */
export default function App() {
	const price = state("");
	const pro = state(false);

	useEffect(() => {
		void Purchases.products(["com.example.pro"]).then(([item]) => { price.value = item?.displayPrice ?? ""; });
		void Purchases.entitlements().then((list) => { pro.value = list.some((t) => t.productId === "com.example.pro"); });
		// 保留の承認やほかの端末での購入は、ここに届く。
		return Purchases.onTransaction((t) => { pro.value = true; void Purchases.finish(t.id); });
	}, []);

	async function buy() {
		const result = await Purchases.purchase("com.example.pro");

		if (result.status === "purchased") {
			pro.value = true;
			await Purchases.finish(result.transaction.id);
		}
	}

	return (
		<View>
			<Text>{pro.value ? "Pro を使えます" : price.value}</Text>
			<Button onPress={() => { void buy(); }}>購入</Button>
			<Button onPress={() => { void Purchases.restore(); }}>購入を復元</Button>
		</View>
	);
}
```

| 呼び出し | 結果 |
|---|---|
| `products(ids)` | 商品 (値段は地域の通貨で書式化済み)。最大 100 件 |
| `purchase(id, { quantity?, appAccountToken? })` | `purchased` / `pending` / `cancelled` |
| `finish(transactionId)` | 内容を渡し終えた取引を閉じる。閉じないと次の起動でも届き直す |
| `entitlements()` | 今有効な権利 (買い切りと有効な購読) |
| `restore()` | App Store と同期して権利を取り直す |
| `manageSubscriptions()` | OS の購読の管理画面 |
| `onTransaction(listener)` | 購入画面の外で確定した取引。前回の起動で閉じなかったものも、最初の登録の後に届く |

- 署名を確かめた取引だけを返します。`jws` を自分のサーバーで確かめることもできます。
- `purchase`、`restore`、`manageSubscriptions` は押下の中で呼びます。
- App Store Connect の設定、StoreKit の設定ファイルでの確認は、まだ CLI から行えません。
