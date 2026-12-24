# バックグラウンドで更新する

`velix/background-tasks` の `BackgroundTasks` で、アプリが前面にないときの更新を予約します。iOS、macOS、Windows、Linux で同じ書き方です。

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

## OS ごとの違い

| | iOS | macOS | Windows、Linux |
|---|---|---|---|
| 始める時刻 | OS が決める | OS が決める | `earliest` の後、条件がそろったとき (60 秒ごとに確かめる) |
| アプリの終了後 | 画面のない起動では何もしない | 予約は消える | 予約は消える |

- Android と Web では使えません。
- iOS の識別子は「アプリの識別子.refresh」と「.processing」で、CLI が Info.plist に書きます。
- デスクトップでは、アプリが起動している間だけ動きます。最小化していても、別のアプリの後ろでも動きます。
- Windows で閉じるボタンの後も動かし続けるには、[`Windows.setKeepRunning`](windows.md) を使います。
- ビルド、テスト、実行はまだしていません。
