# カレンダーとリマインダーを使う (iOS、Android)

`ruvo/calendar` の `Calendar` で、予定とリマインダーを読み書きします。日時は `Date` かミリ秒で渡し、`Date` で受け取ります。

```ts
import { Calendar } from "ruvo/calendar";

/** 明日の 10 時から 1 時間の予定を、15 分前の通知付きで追加する。 */
export async function addMeeting(): Promise<string> {
	if (!(await Calendar.requestAccess("event"))) {
		throw new Error("カレンダーの許可がありません");
	}

	const start = new Date();
	start.setDate(start.getDate() + 1);
	start.setHours(10, 0, 0, 0);
	const end = new Date(start.getTime() + 60 * 60 * 1000);
	const { id } = await Calendar.createEvent({ title: "打ち合わせ", start, end, alarms: [15] });

	return id;
}
```

| 呼び出し | 結果 |
|---|---|
| `status(entity)` / `requestAccess(entity, { writeOnly? })` | `entity` は `"event"` か `"reminder"`。`writeOnly` は iOS 17 以降の追加だけの許可 |
| `calendars(entity)` | カレンダーの一覧 (色は `#rrggbb`) |
| `events(start, end, calendarIds?)` | 期間内の予定。期間は 4 年まで |
| `createEvent(input)` / `updateEvent(id, input)` / `removeEvent(id, { future? })` | 予定の追加、更新、削除 |
| `reminders({ completed?, calendarIds? })` | リマインダー。`completed` を省くとすべて |
| `createReminder(input)` / `updateReminder(id, input)` / `removeReminder(id)` | リマインダーの追加、更新、削除。`alarm: true` で期限に通知 |

`writeOnly` の許可では予定を読めません。まだ尋ねていなければ、読み書きの呼び出しが許可画面を出します。

## Android

予定の呼び方と結果の形は iOS と同じです。権限 (`READ_CALENDAR`、`WRITE_CALENDAR`) は、`ruvo/calendar` を import したアプリのマニフェストにだけ書きます。

- Android には標準のリマインダーがないので、`"reminder"` を指定した呼び出しと `...Reminder` の呼び出しは `unavailable` です。
- `writeOnly` の許可で `createEvent` するときは、`calendarId` を指定します。指定がないと `unavailable` です。
- 予定の `url` は、このアプリ用の欄に保存するので、ほかのカレンダーアプリには表示されません。
- 繰り返しの予定は、`updateEvent` で時刻を変えられず (`invalid`)、ほかの項目はすべての回が変わります。`removeEvent` は `future: true` で全部、省くと最初の一回だけを消します。
- 一度断られると、尋ね直しません。`ruvo dev android` では、起動のたびに前の許可を取り消します。
- 実機では未確認です。
