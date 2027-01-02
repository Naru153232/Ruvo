# ライブアクティビティを出す (iOS 16.2 以降)

`ruvo/live-activities` の `LiveActivities` で、配達や試合、タイマーなど続いている出来事を、ロック画面と Dynamic Island に表示します。

```tsx
import { Button, View } from "ruvo";
import { LiveActivities } from "ruvo/live-activities";

let current = "";

/** 配達の進み具合を表示し、到着したら終える。 */
export default function App() {
	async function start() {
		current = await LiveActivities.start("delivery", {
			title: "配達中", subtitle: "あと 3 件", progress: 0.4, symbol: "bicycle", tint: "#ff7a00",
			endsAt: Date.now() + 20 * 60 * 1000,
		});
	}

	async function arrive() {
		await LiveActivities.update(current, { title: "到着しました", progress: 1, symbol: "checkmark.circle" },
			{ alert: { title: "到着しました" } });
		await LiveActivities.end(current, { dismissal: "default" });
	}

	return (
		<View>
			<Button onPress={() => { void start(); }}>開始</Button>
			<Button onPress={() => { void arrive(); }}>到着</Button>
		</View>
	);
}
```

## 表示の形

表示は決まった形で、内容 (`ActivityContent`) だけを変えます。

| 項目 | ロック画面 | Dynamic Island |
|---|---|---|
| `symbol` (SF Symbols の名前) | 左のアイコン | 左、小さい表示、最小の表示 |
| `title` / `subtitle` | 見出しと説明 | 中央と下 |
| `value` か `endsAt` | 右の値か残り時間 | 右 |
| `progress` (0 から 1) | 下の進み具合 | 下 |
| `tint` (`#rrggbb`) | アイコンと進み具合の色 | 同じ |
| `actions` (4 個まで) | 下のボタン (iOS 17 以降) | 広げた表示の下 |
| `staleTitle` / `staleSubtitle` | `staleDate` を過ぎた後の見出しと説明 | 同じ |

## ボタン

```ts
await LiveActivities.start("lesson", {
	title: "数学", subtitle: "1 限",
	actions: [
		{ id: "present", label: "出席", symbol: "checkmark", tint: "#16a34a" },
		{ id: "absent", label: "欠席", symbol: "xmark", tint: "#dc2626" },
	],
});

LiveActivities.onAction(async (event) => {
	await saveAttendance(event.name, event.selected ? event.actionId : null);
	await LiveActivities.completeAction(event.eventId);
});
```

- 1 つだけが選ばれ、選んでいるボタンをもう一度押すと解除します。表示は、JS を待たずにボタンの処理の中で変わります。
- 押した出来事は端末に保存し、押した順に `onAction` へ届けます。`completeAction` を呼ぶまで残るので、同じ出来事がもう一度届いても困らない処理にしてください。残すのは新しい 100 件までです。
- `completeAction` は保存などの処理が成功した後に呼びます。失敗した分は次の起動でもう一度届くので、保存は `eventId` を鍵にして二重にならないようにします。
- ボタンを使うビルドには、Xcode の `appintentsmetadataprocessor` を使います。一覧を作れないと警告が出て、ボタンが反応しません。 `ruvo dev` の開発用アプリでは使えません。

## 開始時刻を予約する (iOS 26 以降)

```ts
if (await LiveActivities.canSchedule()) {
	await LiveActivities.start("lesson", { title: "数学" },
		{ startsAt: lessonStart, alert: { title: "授業が始まります" } });
}
```

- `startsAt` には `alert` が必須です。時刻が来ると、アプリが閉じていても OS が始めます。
- 予約中の状態は `pending` です。`list()` に含まれ、`end()` で取り消せます。
- 同時に出せる数 (予約中を含む) の上限に達すると `busy` で失敗します。予約できない版では `unavailable` です。

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `enabled()` | 利用者が設定で許しているか |
| `start(name, content, { staleDate?, relevance?, push?, startsAt?, alert? })` | 識別子。`push: true` でサーバーから更新するトークンが `onPushToken` に届く |
| `canSchedule()` | 開始時刻を予約できるか |
| `onAction(listener)` / `completeAction(eventId)` | ボタンを押した出来事 |
| `update(id, content, { alert? })` | 表示を変える。`alert` で端末を鳴らす |
| `end(id, { content?, dismissal?, dismissAt? })` | 終える。`"immediate"` ですぐ消す |
| `list()` | 今の活動 |
| `onStateChange` / `onPushToken` / `onPushToStartToken` | 状態の変化とトークン |

- 表示はウィジェットと同じ拡張機能に入ります。`ruvo build ios` が、使うアプリにだけ入れて Info.plist に `NSSupportsLiveActivities` を書きます。
- 内容は全体で 4 KB までです。自由な部品の組み合わせは未対応です。
