# App Store の評価を頼む (iOS)

`velix/app-review` の `AppReview.request()` は、OS の評価の画面を頼みます。押下の中で呼びます。

```ts
import { AppReview } from "velix/app-review";

/** 目標を達成した押下の中で頼む。画面を出すかどうかは OS が決める (年 3 回まで)。 */
export function celebrate(): void {
	void AppReview.request().catch(() => undefined);
}
```

画面が出たかどうかは分からないので、結果で処理を分けないでください。
