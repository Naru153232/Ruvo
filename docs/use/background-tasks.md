# バックグラウンドで更新する (iOS)

`velix/background-tasks` の `BackgroundTasks` で、アプリが前面にないときの更新を OS に予約します。

```ts
import { BackgroundTasks } from "velix/background-tasks";

/** OS が始めたら新しいデータを取り、終わったら必ず complete を呼ぶ。 */
export function setupRefresh(load: () => Promise<void>): void {
	BackgroundTasks.onRun(async (run) => {
		try {
			await load();
			await BackgroundTasks.complete(run.runId, true);
		} catch {
			await BackgroundTasks.complete(run.runId, false);
		}

		await BackgroundTasks.schedule("refresh", { earliest: Date.now() + 60 * 60 * 1000 });
	});
	void BackgroundTasks.schedule("refresh", { earliest: Date.now() + 60 * 60 * 1000 });
}
```

| 呼び出し | 結果 |
|---|---|
| `schedule(kind, { earliest?, network?, power? })` | `"refresh"` (短い更新) か `"processing"` (電源や通信を条件にできる長めの処理) |
| `cancel(kind)` / `cancelAll()` / `pending()` | 予約の取り消しと一覧 |
| `onRun` / `onExpire` | 始まったときと時間切れのとき |
| `complete(runId, success)` | 終わったことを OS に伝える |

- 実際に始める時刻は OS が決めます。
- 識別子は「アプリの識別子.refresh」と「.processing」で、CLI が Info.plist に書きます。
- 画面のない起動 (アプリが終わっている状態から OS が始めたとき) では JS が動いていないため、何もせずに終えます。
