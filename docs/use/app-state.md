# アプリの状態(AppState)

アプリが手前にあるか背景にあるかを調べます。

```ts
import { effect } from "velix";
import { AppState } from "velix/device";

effect(() =>
	AppState.subscribe((status) => {
		console.log(status === "active" ? "手前" : "背景");
	}),
);
```

`AppState.current` は `active` か `background` です。ホストが切り替えを知らせない環境では `active` のままです。
