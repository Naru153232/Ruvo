# バックグラウンドで更新する

`ruvo/background-tasks` の `BackgroundTasks` で、アプリが前面にないときの更新を予約します。iOS、Android、macOS、Windows、Linux で同じ書き方です。

```ts
import { BackgroundTasks } from "ruvo/background-tasks";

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

| | iOS | Android | macOS | Windows、Linux |
|---|---|---|---|---|
| 始める時刻 | OS が決める | `earliest` の後で OS が決める | OS が決める | `earliest` の後、条件がそろったとき (60 秒ごとに確かめる) |
| アプリの終了後 | 画面のない起動では何もしない | 次に開いたときに実行する | 予約は消える | 予約は消える |

- Web では使えません。
- Android は OS の JobScheduler を使います。`network` は通信できること、`power` は充電中を条件にします。
- Android で画面がないときに始まった分は、JavaScript を動かせないので覚えておきます。次にアプリを開き、`onRun` を登録してから `schedule` や `pending` などを呼ぶと届きます。
- Android の予約は、端末を再起動すると消えます。
- 使うアプリにだけ、CLI が AndroidManifest.xml にサービスと `ACCESS_NETWORK_STATE` の権限を書きます。
- iOS の識別子は「アプリの識別子.refresh」と「.processing」で、CLI が Info.plist に書きます。
- デスクトップでは、アプリが起動している間だけ動きます。最小化していても、別のアプリの後ろでも動きます。
- Windows で閉じるボタンの後も動かし続けるには、[`Windows.setKeepRunning`](windows.md) を使います。
- ビルド、テスト、実行はまだしていません。
